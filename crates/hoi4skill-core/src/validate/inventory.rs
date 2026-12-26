use super::*;
use rayon::prelude::*;

#[derive(Default)]
pub(super) struct ValidationScan {
    pub textures: TextureUses,
    pub sites: ReferenceSites,
    pub ids: BTreeMap<String, BTreeSet<PathBuf>>,
    pub namespaces: BTreeMap<String, BTreeSet<PathBuf>>,
    pub localisation_keys: BTreeSet<String>,
    pub localisation_refs: BTreeMap<String, BTreeSet<PathBuf>>,
    pub optional_localisation_refs: BTreeMap<String, BTreeSet<PathBuf>>,
    pub sprite_names: BTreeSet<String>,
    pub raw_gfx_names: BTreeSet<String>,
    pub gfx_refs: BTreeMap<String, BTreeSet<PathBuf>>,
    pub idea_picture_refs: BTreeMap<String, BTreeSet<PathBuf>>,
    pub event_picture_refs: BTreeMap<String, BTreeSet<PathBuf>>,
    pub tag_refs: BTreeMap<String, BTreeSet<PathBuf>>,
    pub focus_refs: BTreeMap<String, BTreeSet<PathBuf>>,
    pub local_focus_ids: BTreeSet<String>,
    pub game_data_refs: GameDataRefs,
    pub indexed_history_files: Vec<PathBuf>,
    pub reporter: Reporter,
}

impl ValidationScan {
    pub(super) fn merge(&mut self, other: Self) {
        for (path, uses) in other.textures {
            self.textures.entry(path).or_default().extend(uses);
        }
        self.sites.extend(other.sites);
        merge_validation_ref_map(&mut self.ids, other.ids);
        merge_validation_ref_map(&mut self.namespaces, other.namespaces);
        self.localisation_keys.extend(other.localisation_keys);
        merge_validation_ref_map(&mut self.localisation_refs, other.localisation_refs);
        merge_validation_ref_map(
            &mut self.optional_localisation_refs,
            other.optional_localisation_refs,
        );
        self.sprite_names.extend(other.sprite_names);
        self.raw_gfx_names.extend(other.raw_gfx_names);
        merge_validation_ref_map(&mut self.gfx_refs, other.gfx_refs);
        merge_validation_ref_map(&mut self.idea_picture_refs, other.idea_picture_refs);
        merge_validation_ref_map(&mut self.event_picture_refs, other.event_picture_refs);
        merge_validation_ref_map(&mut self.tag_refs, other.tag_refs);
        merge_validation_ref_map(&mut self.focus_refs, other.focus_refs);
        self.local_focus_ids.extend(other.local_focus_ids);
        self.game_data_refs.merge(other.game_data_refs);
        self.indexed_history_files
            .extend(other.indexed_history_files);
        self.reporter.append(other.reporter);
    }
}

pub(super) fn merge_validation_ref_map(
    target: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    source: BTreeMap<String, BTreeSet<PathBuf>>,
) {
    for (key, paths) in source {
        target.entry(key).or_default().extend(paths);
    }
}

pub(super) fn scan_validation_files(
    profile: fn(&str, std::time::Duration),
    root: &Path,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
) -> EngineResult<ValidationScan> {
    let texture_started = std::time::Instant::now();
    let texture_resolver = ValidationTextureResolver::new(root, game_index)?;
    profile("texture_resolver", texture_started.elapsed());
    let inventory_started = std::time::Instant::now();
    let mut files = collect_file_work_parallel(
        root,
        &["txt", "mod", "gfx", "gui", "asset", "yml", "yaml", "jsonl"],
    )?;
    if purpose.is_project_check() {
        files.retain(|file| !is_internal_validation_path(root, &file.path));
    }
    profile("file_inventory", inventory_started.elapsed());

    let fs_source = FsSourceOverlay::new(root);
    let view = SourceView {
        root,
        source: &fs_source,
        cancel: &NeverCancel,
        files: Vec::new(),
    };
    scan_inventory(
        &view,
        &files,
        game_index,
        options,
        purpose,
        &texture_resolver,
        profile,
    )
}

pub(super) fn scan_inventory(
    view: &SourceView<'_>,
    files: &[FileWork],
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    texture_resolver: &ValidationTextureResolver,
    profile: fn(&str, std::time::Duration),
) -> EngineResult<ValidationScan> {
    view.cancel.check()?;
    let chunks = plan_byte_balanced_chunks(files);
    let parsing_started = std::time::Instant::now();
    let partials = chunks
        .par_iter()
        .map(|chunk| {
            let mut partial = ValidationScan::default();
            for file in &files[chunk.start..chunk.end] {
                view.cancel.check()?;
                let bytes = view.bytes(&file.path)?;
                scan_validation_file(
                    &bytes,
                    view.cancel,
                    &file.path,
                    bytes.len() as u64,
                    game_index,
                    texture_resolver,
                    options,
                    purpose,
                    &mut partial,
                )?;
            }
            Ok(partial)
        })
        .collect::<EngineResult<Vec<_>>>()?;
    profile("file_parsing", parsing_started.elapsed());
    let merge_started = std::time::Instant::now();
    let mut scan = ValidationScan::default();
    for partial in partials {
        view.cancel.check()?;
        scan.merge(partial);
    }
    check_headers(
        matches!(texture_resolver, ValidationTextureResolver::Overlay(_)).then_some(view.source),
        view.cancel,
        std::mem::take(&mut scan.textures),
        &mut scan.reporter,
    )?;
    profile("scan_merge", merge_started.elapsed());
    Ok(scan)
}

fn scan_validation_file(
    bytes: &[u8],
    cancel: &dyn CancelProbe,
    file: &Path,
    file_bytes: u64,
    game_index: Option<&GameIndex>,
    texture_resolver: &ValidationTextureResolver,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    scan: &mut ValidationScan,
) -> EngineResult<()> {
    let ext = file
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let norm = slash_path(file);
    if norm.contains("/history/countries/") || norm.contains("/history/states/") {
        scan.indexed_history_files.push(file.to_path_buf());
    }
    if matches!(ext.as_str(), "txt" | "mod" | "gfx" | "gui" | "asset") {
        let raw_text = String::from_utf8_lossy(bytes);
        let text = raw_text.trim_start_matches('\u{feff}');
        let mut local = ValidationScan::default();
        let combined = scan; // Merge only after extracting offsets from this file.
        let scan = &mut local;
        let cleaned = strip_comments_checked(text, cancel)?;
        if file_bytes >= 512 * 1024 && rayon::current_num_threads() > 1 {
            scan_large_script_file(
                cancel,
                file,
                &norm,
                &ext,
                &raw_text,
                text,
                &cleaned,
                game_index,
                texture_resolver,
                options,
                purpose,
                scan,
            );
        } else {
            check_script_syntax_for_purpose(file, &raw_text, &cleaned, purpose, &mut scan.reporter);
            cancel.check()?;
            collect_ids_and_namespaces(
                file,
                text,
                &mut scan.ids,
                &mut scan.namespaces,
                &mut scan.reporter,
            );
            cancel.check()?;
            collect_localisation_refs_for_purpose(
                file,
                &cleaned,
                purpose,
                &mut scan.localisation_refs,
                &mut scan.optional_localisation_refs,
                &mut scan.reporter,
            );
            if ext == "gfx" && norm.contains("/interface/") {
                scan.raw_gfx_names.extend(raw_gfx_name_assignments(text));
                check_sprite_textures_with_resolver(
                    texture_resolver,
                    file,
                    &raw_text,
                    &cleaned,
                    &mut scan.sprite_names,
                    &mut scan.textures,
                    &mut scan.reporter,
                );
            } else {
                collect_gfx_refs_cleaned(file, &cleaned, &mut scan.gfx_refs);
            }
            cancel.check()?;
            collect_idea_picture_refs_cleaned(
                file,
                &cleaned,
                &mut scan.idea_picture_refs,
                &mut scan.reporter,
            );
            collect_event_picture_refs_cleaned(file, &cleaned, &mut scan.event_picture_refs);
            collect_country_tag_refs_cleaned(file, &cleaned, &mut scan.tag_refs);
            collect_focus_refs_cleaned(
                file,
                &cleaned,
                &mut scan.focus_refs,
                &mut scan.local_focus_ids,
            );
            cancel.check()?;
            collect_game_data_refs_cleaned(file, &cleaned, &mut scan.game_data_refs);
            cancel.check()?;
            check_script_semantics_cleaned(
                file,
                &raw_text,
                &cleaned,
                game_index,
                options,
                purpose,
                &mut scan.reporter,
            );
            cancel.check()?;
            check_unresolved_generation_markers_for_purpose(
                file,
                &raw_text,
                options,
                purpose,
                &mut scan.reporter,
            );
        }
        cancel.check()?;
        local.capture_sites(file, &raw_text, &cleaned, game_index, cancel)?;
        combined.merge(local);
    } else if matches!(ext.as_str(), "yml" | "yaml") {
        if norm.contains("/localisation/") {
            let raw_text = String::from_utf8_lossy(bytes);
            let text = raw_text.as_ref();
            let check_content = |reporter: &mut Reporter| {
                check_localisation_content_for_purpose_checked(
                    cancel, file, bytes, text, purpose, reporter,
                )
            };
            let check_indexed = |reporter: &mut Reporter| {
                check_indexed_localisation_tokens_checked(
                    cancel, file, text, game_index, options, reporter,
                )
            };
            if file_bytes >= 512 * 1024 && rayon::current_num_threads() > 1 {
                let mut content_reporter = Reporter::default();
                let mut indexed_reporter = Reporter::default();
                let (content, indexed) = rayon::join(
                    || check_content(&mut content_reporter),
                    || check_indexed(&mut indexed_reporter),
                );
                content?;
                indexed?;
                scan.reporter.append(content_reporter);
                scan.reporter.append(indexed_reporter);
            } else {
                check_content(&mut scan.reporter)?;
                check_indexed(&mut scan.reporter)?;
            }
            if game_index.is_none() {
                collect_localisation_keys(text, &mut scan.localisation_keys);
            }
        } else {
            let text = decode_text(bytes);
            check_yaml_duplicate_keys_checked(cancel, file, &text, &mut scan.reporter)?;
        }
    } else if ext == "jsonl" {
        let text = decode_text(bytes);
        check_jsonl_duplicate_keys_checked(cancel, file, &text, &mut scan.reporter)?;
    }
    cancel.check()
}

#[allow(clippy::too_many_arguments)]
fn scan_large_script_file(
    cancel: &dyn CancelProbe,
    file: &Path,
    norm: &str,
    ext: &str,
    raw_text: &str,
    text: &str,
    cleaned: &str,
    game_index: Option<&GameIndex>,
    texture_resolver: &ValidationTextureResolver,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    scan: &mut ValidationScan,
) {
    let mut structure_reporter = Reporter::default();
    let mut localisation_reporter = Reporter::default();
    let mut gfx_reporter = Reporter::default();
    let mut picture_reporter = Reporter::default();
    let mut semantic_fields_reporter = Reporter::default();
    let mut marker_reporter = Reporter::default();

    let ValidationScan {
        ids,
        namespaces,
        localisation_refs,
        optional_localisation_refs,
        sprite_names,
        textures,
        raw_gfx_names,
        gfx_refs,
        idea_picture_refs,
        event_picture_refs,
        tag_refs,
        focus_refs,
        local_focus_ids,
        game_data_refs,
        reporter,
        ..
    } = scan;

    rayon::scope(|scope| {
        scope.spawn(|_| {
            if cancel.is_cancelled() {
                return;
            }
            check_script_syntax_for_purpose(
                file,
                raw_text,
                cleaned,
                purpose,
                &mut structure_reporter,
            );
            collect_ids_and_namespaces(file, text, ids, namespaces, &mut structure_reporter);
        });
        scope.spawn(|_| {
            if cancel.is_cancelled() {
                return;
            }
            collect_localisation_refs_for_purpose(
                file,
                cleaned,
                purpose,
                localisation_refs,
                optional_localisation_refs,
                &mut localisation_reporter,
            );
        });
        scope.spawn(|_| {
            if cancel.is_cancelled() {
                return;
            }
            if ext == "gfx" && norm.contains("/interface/") {
                raw_gfx_names.extend(raw_gfx_name_assignments(text));
                check_sprite_textures_with_resolver(
                    texture_resolver,
                    file,
                    raw_text,
                    cleaned,
                    sprite_names,
                    textures,
                    &mut gfx_reporter,
                );
            } else {
                collect_gfx_refs_cleaned(file, cleaned, gfx_refs);
            }
        });
        scope.spawn(|_| {
            if cancel.is_cancelled() {
                return;
            }
            collect_idea_picture_refs_cleaned(
                file,
                cleaned,
                idea_picture_refs,
                &mut picture_reporter,
            );
            collect_event_picture_refs_cleaned(file, cleaned, event_picture_refs);
            collect_country_tag_refs_cleaned(file, cleaned, tag_refs);
        });
        scope.spawn(|_| {
            if cancel.is_cancelled() {
                return;
            }
            collect_focus_refs_cleaned(file, cleaned, focus_refs, local_focus_ids);
        });
        scope.spawn(|_| collect_game_data_refs_cleaned(file, cleaned, game_data_refs));
        let checks_script_semantics = norm.contains("/common/")
            || norm.contains("/events/")
            || norm.contains("/history/")
            || norm.ends_with(".txt");
        if checks_script_semantics {
            scope.spawn(|_| {
                if !cancel.is_cancelled() {
                    check_script_semantics_cleaned(
                        file,
                        raw_text,
                        cleaned,
                        game_index,
                        options,
                        purpose,
                        &mut semantic_fields_reporter,
                    );
                }
            });
        }
        scope.spawn(|_| {
            if cancel.is_cancelled() {
                return;
            }
            check_unresolved_generation_markers_for_purpose(
                file,
                raw_text,
                options,
                purpose,
                &mut marker_reporter,
            );
        });
    });

    reporter.append(structure_reporter);
    reporter.append(localisation_reporter);
    reporter.append(gfx_reporter);
    reporter.append(picture_reporter);
    reporter.append(semantic_fields_reporter);
    reporter.append(marker_reporter);
}
