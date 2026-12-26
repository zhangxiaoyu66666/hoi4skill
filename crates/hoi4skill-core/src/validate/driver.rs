use super::*;

#[cfg(feature = "cli-workflows")]
pub fn check_request_scope_for_new_mod(root: &Path, request: &str, reporter: &mut Reporter) {
    let scope = requirement_scope_contract(request, false, "TAG", "feature");
    if !scope
        .authorized_systems
        .iter()
        .any(|system| system == "new_mod_descriptor")
    {
        return;
    }

    for (system, paths) in [
        (
            "country_definition",
            &["common/country_tags", "common/countries"][..],
        ),
        ("country_history", &["history/countries"][..]),
        ("state_history", &["history/states"][..]),
        ("initial_units", &["history/units"][..]),
        ("characters", &["common/characters"][..]),
        ("english_localisation", &["localisation/english"][..]),
        ("decisions", &["common/decisions"][..]),
        ("technologies", &["common/technologies"][..]),
        ("custom_gui", &["common/scripted_guis"][..]),
    ] {
        if scope
            .authorized_systems
            .iter()
            .any(|authorized| authorized == system)
        {
            continue;
        }
        for relative in paths {
            let path = root.join(relative);
            if path.exists() {
                reporter.emit("error", "general", Site::file(&path), format!(
                    "{}: request-scope violation; `{relative}` exists but the literal new-mod request did not authorize `{system}`",
                    path.display()
                ));
            }
        }
    }
}

pub fn validate_mod(root: &Path, game_index: Option<&GameIndex>) -> EngineResult<Reporter> {
    validate_mod_with_options(root, game_index, ValidationOptions::default())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ValidationOptions {
    pub strict_code_index: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ValidationPurpose {
    #[default]
    Authoring,
    ProjectCheck,
}

impl ValidationPurpose {
    pub(super) fn is_project_check(self) -> bool {
        self == Self::ProjectCheck
    }
}

pub(super) fn is_internal_validation_path(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .ok()
        .is_some_and(|relative| slash_path(relative).starts_with(".hoi4skill/"))
}

pub fn validate_mod_with_options(
    root: &Path,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
) -> EngineResult<Reporter> {
    validate_mod_with_options_and_purpose(root, game_index, options, ValidationPurpose::Authoring)
}

pub fn validate_mod_with_options_and_purpose(
    root: &Path,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
) -> EngineResult<Reporter> {
    validate_mod_profiled(root, game_index, options, purpose, |_, _| {})
}

pub fn validate_mod_profiled(
    root: &Path,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    profile: fn(&str, std::time::Duration),
) -> EngineResult<Reporter> {
    let mut reporter = Reporter::default();
    let base_game_index = game_index;
    let mut effective_game_index = None;
    let mut layer_base = None;
    if let Some(index) = base_game_index {
        let root_key = slash_path(root).to_ascii_lowercase();
        let already_indexed = index
            .indexed_roots
            .iter()
            .any(|indexed| slash_path(indexed).to_ascii_lowercase() == root_key);
        if !already_indexed {
            let fallback_roots = index
                .indexed_roots
                .iter()
                .cloned()
                .chain(std::iter::once(root.to_path_buf()))
                .collect::<Vec<_>>();
            let fallback_plan = LayeredSourcePlan::from_roots(&fallback_roots)?;
            let target_declares_replace = fallback_plan
                .layer_index(root)
                .is_some_and(|layer| fallback_plan.layer_declares_replace_paths(layer));
            let mut validation_index = if target_declares_replace {
                let dependencies = index
                    .indexed_roots
                    .iter()
                    .filter(|indexed| {
                        !slash_path(indexed).eq_ignore_ascii_case(&slash_path(&index.game_root))
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                build_game_index_with_profile_for_target(
                    &index.game_root,
                    &dependencies,
                    root,
                    GameIndexProfile::Validation,
                    LayeredScanOptions::effective(),
                )?
            } else {
                layer_base = Some(index);
                GameIndex {
                    game_root: index.game_root.clone(),
                    indexed_roots: index.indexed_roots.clone(),
                    suppress_related_symbol_search: index.suppress_related_symbol_search,
                    ..Default::default()
                }
            };
            if root.is_dir() {
                validation_index.indexed_roots.push(root.to_path_buf());
                if !target_declares_replace {
                    collect_game_index_root_with_profile(
                        &mut validation_index,
                        root,
                        GameIndexProfile::Validation,
                    )?;
                }
            }
            effective_game_index = Some(validation_index);
        }
    }

    // replace_path removes lower-layer symbols. Only an additive target
    // can be represented by a pair of borrowed indices.
    let effective = match (layer_base, effective_game_index.as_ref()) {
        (Some(base), Some(target)) => Some(ValidationIndex::disk(base, target)),
        (_, index) => index.or(base_game_index).map(ValidationIndex::single),
    };
    let game_index = effective.as_ref();
    let mut scan = ValidationScan::default();
    let scan_started = std::time::Instant::now();

    if !root.exists() {
        reporter.emit(
            "error",
            "general",
            Site::file(root),
            format!("{}: path does not exist", root.display()),
        );
    } else if !root.is_dir() {
        reporter.emit(
            "error",
            "general",
            Site::file(root),
            format!("{}: path is not a directory", root.display()),
        );
    } else {
        let validates_game_root = purpose.is_project_check()
            && game_index.is_some_and(|index| {
                slash_path(&index.base.game_root).eq_ignore_ascii_case(&slash_path(root))
            });
        if !validates_game_root {
            check_descriptor(root, &mut reporter);
        }
        scan = scan_validation_files(profile, root, game_index, options, purpose)?;
        reporter.append(std::mem::take(&mut scan.reporter));
    }
    profile("file_scan", scan_started.elapsed());

    finish_validation(
        reporter,
        scan,
        game_index,
        base_game_index,
        options,
        purpose,
        Some(root),
        &NeverCancel,
        profile,
    )
}

/// Validate project files against the effective index built for this generation.
/// Dependency files supply definitions and assets but do not produce project
/// diagnostics. A descriptor is checked only if supplied by the host.
pub fn validate_overlay(
    source: &dyn SourceOverlay,
    index: &GameIndex,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    let view = SourceView::new(Path::new("."), source, cancel)?;
    let mut assets = BTreeMap::new();
    for file in &view.files {
        cancel.check()?;
        let key = path_key(&file.path);
        if crate::snapshot::is_asset(&key) {
            assets.insert(key, file.path.clone());
        }
    }
    validate_view(
        &view,
        &ValidationIndex::single(index),
        &assets,
        None,
        options,
        purpose,
    )
}

/// Validate a complete generation using the snapshot's retained asset inventory.
pub fn validate_snapshot(
    source: &dyn SourceOverlay,
    snapshot: &IndexSnapshot,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    validate_selection(source, snapshot, None, options, purpose, cancel)
}

/// Validate only the requested effective project paths. Supply the snapshot
/// from this exact generation. Removed files and lower layers emit no issues.
pub fn validate_overlay_targets(
    source: &dyn SourceOverlay,
    snapshot: &IndexSnapshot,
    targets: &[PathBuf],
    options: ValidationOptions,
    purpose: ValidationPurpose,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    validate_selection(source, snapshot, Some(targets), options, purpose, cancel)
}
fn validate_selection(
    source: &dyn SourceOverlay,
    snapshot: &IndexSnapshot,
    targets: Option<&[PathBuf]>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    cancel.check()?;
    let mut files = Vec::new();
    if let Some(targets) = targets {
        for path in targets {
            cancel.check()?;
            if let Some(file) = snapshot.files.get(&path_key(&virtual_path(path)?)) {
                files.push(file.clone());
            }
        }
    } else {
        for file in snapshot.files.values() {
            cancel.check()?;
            files.push(file.clone());
        }
    }
    files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    files.dedup_by(|a, b| a.path == b.path);
    if files.is_empty() {
        return Ok(Reporter::default());
    }
    let view = SourceView {
        root: Path::new("."),
        source,
        cancel,
        files,
    };
    let index = ValidationIndex::snapshot(snapshot);
    validate_view(
        &view,
        &index,
        &snapshot.assets,
        targets.map(|_| snapshot),
        options,
        purpose,
    )
}

fn validate_view(
    view: &SourceView<'_>,
    index: &ValidationIndex<'_>,
    assets: &BTreeMap<String, PathBuf>,
    context: Option<&IndexSnapshot>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
) -> EngineResult<Reporter> {
    let cancel = view.cancel;
    let mut files = Vec::new();
    let mut reporter = Reporter::default();
    for file in &view.files {
        cancel.check()?;
        let key = path_key(&file.path);
        if file.layer != SourceLayer::ProjectMod {
            continue;
        }
        let path = view.root.join(&file.path);
        if key == "descriptor.mod" {
            check_descriptor_text(&path, &view.text(&path)?, &mut reporter);
        }
        if !matches!(
            key.rsplit('.').next(),
            Some("txt" | "mod" | "gfx" | "gui" | "asset" | "yml" | "yaml" | "jsonl")
        ) {
            continue;
        }
        if purpose.is_project_check() && is_internal_validation_path(view.root, &path) {
            continue;
        }
        files.push(FileWork {
            path,
            bytes: file.bytes,
        });
    }
    let resolver = ValidationTextureResolver::Overlay(assets);
    let mut scan = scan_inventory(
        view,
        &files,
        Some(index),
        options,
        purpose,
        &resolver,
        |_, _| {},
    )?;
    reporter.append(std::mem::take(&mut scan.reporter));
    if let Some(snapshot) = context {
        snapshot.extend_context(&mut scan.files, &mut scan.ids, &mut scan.namespaces, cancel)?;
    }
    finish_validation(
        reporter,
        scan,
        Some(index),
        None,
        options,
        purpose,
        None,
        cancel,
        |_, _| {},
    )
}

fn finish_validation(
    mut reporter: Reporter,
    scan: ValidationScan,
    game_index: Option<&ValidationIndex<'_>>,
    base_game_index: Option<&GameIndex>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    disk_root: Option<&Path>,
    cancel: &dyn CancelProbe,
    profile: fn(&str, std::time::Duration),
) -> EngineResult<Reporter> {
    cancel.check()?;
    let cross_reference_started = std::time::Instant::now();

    let ValidationScan {
        files,
        textures: _,
        sites,
        ids,
        namespaces,
        localisation_keys,
        localisation_refs,
        optional_localisation_refs,
        sprite_names,
        raw_gfx_names,
        gfx_refs,
        idea_picture_refs,
        event_picture_refs,
        tag_refs,
        focus_refs,
        local_focus_ids,
        game_data_refs,
        indexed_history_files,
        reporter: _,
    } = scan;

    if game_index.is_none() && !indexed_history_files.is_empty() {
        reporter.emit("error", "general", Site::file(&indexed_history_files[0]), format!(
            "history files require indexed validation with --game-root before completion can be claimed: {}",
            indexed_history_files
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if options.strict_code_index && game_index.is_none() {
        reporter.emit("error", "general", Site::default(),
            "strict code index validation requires --game-root, and --mod-path for every dependency mod; final output cannot be accepted without checking generated code against the local HOI4/dependency codebase"
                .to_string(),
        );
    }

    reporter.append(report_duplicate_ids_checked(
        &files,
        &ids,
        &namespaces,
        cancel,
    )?);
    reporter.append(report_localisation_refs_checked(
        &files,
        &localisation_refs,
        &optional_localisation_refs,
        &localisation_keys,
        game_index,
        base_game_index,
        options,
        cancel,
    )?);
    reporter.append(report_picture_refs_checked(
        &files,
        &gfx_refs,
        &idea_picture_refs,
        &event_picture_refs,
        &sprite_names,
        &raw_gfx_names,
        game_index,
        options,
        purpose,
        cancel,
    )?);
    reporter.append(report_indexed_game_data_refs_checked(
        &files,
        &tag_refs,
        &game_data_refs,
        game_index,
        options,
        cancel,
    )?);
    reporter.append(report_focus_refs_checked(
        &files,
        &focus_refs,
        &local_focus_ids,
        game_index,
        cancel,
    )?);
    if let Some(root) = disk_root {
        reporter.append(report_localisation_vfs_shadowing(
            root,
            game_index.map(ValidationIndex::roots),
        ));
    }
    reporter.locate_references(&sites, cancel)?;
    profile("cross_references", cross_reference_started.elapsed());

    if purpose.is_project_check() {
        reporter.deduplicate_checked(cancel)?;
    }

    cancel.check()?;
    Ok(reporter)
}

pub fn check_descriptor(root: &Path, reporter: &mut Reporter) {
    let path = root.join("descriptor.mod");
    if !path.exists() {
        reporter.emit(
            "error",
            "general",
            Site::file(&path),
            format!("{}: missing descriptor.mod", path.display()),
        );
        return;
    }
    match try_read_utf8_lossy(&path) {
        Ok(text) => check_descriptor_text(&path, &text, reporter),
        Err(err) => reporter.emit("error", "general", Site::file(&path), err.to_string()),
    }
}

fn check_descriptor_text(path: &Path, text: &str, reporter: &mut Reporter) {
    for key in ["name", "supported_version"] {
        if !text
            .lines()
            .any(|line| line.trim_start().starts_with(&format!("{key}=")))
        {
            reporter.emit(
                "warning",
                "general",
                Site::symbol(path, key),
                format!("{}: missing {key}= metadata", path.display()),
            );
        }
    }
}
