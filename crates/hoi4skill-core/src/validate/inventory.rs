use super::*;

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct FileId(pub(crate) u32);
pub(super) trait PathRef: Ord + Clone {
    fn path<'a>(&'a self, files: &'a [PathBuf]) -> &'a Path;
}
impl PathRef for PathBuf {
    fn path<'a>(&'a self, _: &'a [PathBuf]) -> &'a Path {
        self
    }
}
impl PathRef for FileId {
    fn path<'a>(&'a self, files: &'a [PathBuf]) -> &'a Path {
        &files[self.0 as usize]
    }
}

#[derive(Default)]
pub(super) struct ValidationScan<P = FileId> {
    pub files: Vec<PathBuf>,
    pub textures: TextureUses,
    pub sites: ReferenceSites,
    pub ids: BTreeMap<String, BTreeSet<P>>,
    pub namespaces: BTreeMap<String, BTreeSet<P>>,
    pub localisation_keys: BTreeSet<String>,
    pub localisation_refs: BTreeMap<String, BTreeSet<P>>,
    pub optional_localisation_refs: BTreeMap<String, BTreeSet<P>>,
    pub sprite_names: BTreeSet<String>,
    pub raw_gfx_names: BTreeSet<String>,
    pub gfx_refs: BTreeMap<String, BTreeSet<P>>,
    pub idea_picture_refs: BTreeMap<String, BTreeSet<P>>,
    pub event_picture_refs: BTreeMap<String, BTreeSet<P>>,
    pub tag_refs: BTreeMap<String, BTreeSet<P>>,
    pub focus_refs: BTreeMap<String, BTreeSet<P>>,
    pub local_focus_ids: BTreeSet<String>,
    pub game_data_refs: GameDataRefs<P>,
    pub indexed_history_files: Vec<PathBuf>,
    pub reporter: Reporter,
}

impl ValidationScan {
    pub(super) fn merge(&mut self, other: Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        self.files.extend(other.files);
        for (path, uses) in other.textures {
            cancel.check()?;
            self.textures.entry(path).or_default().extend(uses);
        }
        for (path, sites) in other.sites {
            cancel.check()?;
            self.sites.insert(path, sites);
        }
        merge_validation_ref_map(&mut self.ids, other.ids, cancel)?;
        merge_validation_ref_map(&mut self.namespaces, other.namespaces, cancel)?;
        for value in other.localisation_keys {
            cancel.check()?;
            self.localisation_keys.insert(value);
        }
        merge_validation_ref_map(&mut self.localisation_refs, other.localisation_refs, cancel)?;
        merge_validation_ref_map(
            &mut self.optional_localisation_refs,
            other.optional_localisation_refs,
            cancel,
        )?;
        for value in other.sprite_names {
            cancel.check()?;
            self.sprite_names.insert(value);
        }
        for value in other.raw_gfx_names {
            cancel.check()?;
            self.raw_gfx_names.insert(value);
        }
        merge_validation_ref_map(&mut self.gfx_refs, other.gfx_refs, cancel)?;
        merge_validation_ref_map(&mut self.idea_picture_refs, other.idea_picture_refs, cancel)?;
        merge_validation_ref_map(
            &mut self.event_picture_refs,
            other.event_picture_refs,
            cancel,
        )?;
        merge_validation_ref_map(&mut self.tag_refs, other.tag_refs, cancel)?;
        merge_validation_ref_map(&mut self.focus_refs, other.focus_refs, cancel)?;
        for value in other.local_focus_ids {
            cancel.check()?;
            self.local_focus_ids.insert(value);
        }
        self.game_data_refs.merge(other.game_data_refs, cancel)?;
        self.indexed_history_files
            .extend(other.indexed_history_files);
        self.reporter.append(other.reporter);
        cancel.check()
    }
}

pub(super) fn merge_validation_ref_map<P: Ord>(
    target: &mut BTreeMap<String, BTreeSet<P>>,
    source: BTreeMap<String, BTreeSet<P>>,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    for (key, paths) in source {
        cancel.check()?;
        target.entry(key).or_default().extend(paths);
    }
    Ok(())
}

pub(super) fn scan_validation_files(
    profile: fn(&str, std::time::Duration),
    root: &Path,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
) -> EngineResult<ValidationScan> {
    let texture_started = std::time::Instant::now();
    let texture_resolver =
        ValidationTextureResolver::new(root, game_index.map(ValidationIndex::roots))?;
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
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    texture_resolver: &ValidationTextureResolver,
    profile: fn(&str, std::time::Duration),
) -> EngineResult<ValidationScan> {
    view.cancel.check()?;
    if files.len() > u32::MAX as usize {
        return Err(EngineError::Analysis(
            "inventory exceeds file ID range".into(),
        ));
    }
    let parsing_started = std::time::Instant::now();
    let mut scan = ValidationScan::default();
    let mut merge_time = std::time::Duration::ZERO;
    ordered_chunks(
        files,
        view.cancel,
        |chunk| {
            let mut partial = ValidationScan::default();
            for (offset, file) in files[chunk.start..chunk.end].iter().enumerate() {
                view.cancel.check()?;
                let id = FileId((chunk.start + offset) as u32);
                let bytes = view.bytes(&file.path)?;
                partial.files.push(file.path.clone());
                scan_validation_file(
                    &bytes,
                    view.cancel,
                    &file.path,
                    id,
                    bytes.len() as u64,
                    game_index,
                    texture_resolver,
                    options,
                    purpose,
                    &mut partial,
                )?;
            }
            Ok(partial)
        },
        |partial| {
            let start = std::time::Instant::now();
            scan.merge(partial, view.cancel)?;
            merge_time += start.elapsed();
            Ok(())
        },
    )?;
    profile(
        "file_parsing",
        parsing_started.elapsed().saturating_sub(merge_time),
    );
    let merge_started = std::time::Instant::now();
    check_headers(
        matches!(texture_resolver, ValidationTextureResolver::Overlay(_)).then_some(view.source),
        view.cancel,
        std::mem::take(&mut scan.textures),
        &mut scan.reporter,
    )?;
    profile("scan_merge", merge_time + merge_started.elapsed());
    Ok(scan)
}

fn scan_validation_file(
    bytes: &[u8],
    cancel: &dyn CancelProbe,
    file: &Path,
    id: FileId,
    file_bytes: u64,
    game_index: Option<&ValidationIndex<'_>>,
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

        if ext == "txt"
            && super::fused::scan(
                file, id, &norm, &raw_text, game_index, options, purpose, cancel, scan,
            )?
        {
            return cancel.check();
        }
        legacy_script(
            file,
            &raw_text,
            id,
            &ext,
            file_bytes,
            game_index,
            texture_resolver,
            options,
            purpose,
            cancel,
            scan,
        )?;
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
    game_index: Option<&ValidationIndex<'_>>,
    texture_resolver: &ValidationTextureResolver,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    scan: &mut ValidationScan<PathBuf>,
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

// Compatibility collectors only run for non-script assets and malformed input.
// Collapse the legacy single-file paths before joining the chunk.
impl ValidationScan<PathBuf> {
    fn intern(self, id: FileId) -> ValidationScan {
        let once = |map: BTreeMap<String, BTreeSet<PathBuf>>| {
            map.into_keys().map(|k| (k, BTreeSet::from([id]))).collect()
        };
        ValidationScan {
            ids: once(self.ids),
            namespaces: once(self.namespaces),
            localisation_refs: once(self.localisation_refs),
            optional_localisation_refs: once(self.optional_localisation_refs),
            gfx_refs: once(self.gfx_refs),
            idea_picture_refs: once(self.idea_picture_refs),
            event_picture_refs: once(self.event_picture_refs),
            tag_refs: once(self.tag_refs),
            focus_refs: once(self.focus_refs),
            game_data_refs: GameDataRefs {
                buildings: once(self.game_data_refs.buildings),
                resources: once(self.game_data_refs.resources),
                ideologies: once(self.game_data_refs.ideologies),
                traits: once(self.game_data_refs.traits),
                equipment: once(self.game_data_refs.equipment),
                technologies: once(self.game_data_refs.technologies),
                technology_categories: once(self.game_data_refs.technology_categories),
                sub_units: once(self.game_data_refs.sub_units),
                wargoal_types: once(self.game_data_refs.wargoal_types),
                modifiers: once(self.game_data_refs.modifiers),
                ideas: once(self.game_data_refs.ideas),
                dynamic_modifiers: once(self.game_data_refs.dynamic_modifiers),
                dynamic_modifier_variables: once(self.game_data_refs.dynamic_modifier_variables),
                advisor_slots: self.game_data_refs.advisor_slots,
                building_levels: self
                    .game_data_refs
                    .building_levels
                    .into_iter()
                    .map(|r| BuildingLevelRef {
                        path: id,
                        level: r.level,
                        building: r.building,
                    })
                    .collect(),
            },
            files: self.files,
            textures: self.textures,
            sites: self.sites,
            localisation_keys: self.localisation_keys,
            sprite_names: self.sprite_names,
            raw_gfx_names: self.raw_gfx_names,
            local_focus_ids: self.local_focus_ids,
            indexed_history_files: self.indexed_history_files,
            reporter: self.reporter,
        }
    }
}

fn legacy_script(
    file: &Path,
    raw_text: &str,
    id: FileId,
    ext: &str,
    file_bytes: u64,
    game_index: Option<&ValidationIndex<'_>>,
    texture_resolver: &ValidationTextureResolver,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    cancel: &dyn CancelProbe,
    scan: &mut ValidationScan,
) -> EngineResult<()> {
    let norm = slash_path(file);
    let text = raw_text.trim_start_matches('\u{feff}');
    let mut local = ValidationScan::<PathBuf>::default();
    let combined = scan; // Merge only after extracting offsets from this file.
    let scan = &mut local;
    let cleaned = strip_comments_checked(text, cancel)?;
    if file_bytes >= 512 * 1024 && rayon::current_num_threads() > 1 {
        scan_large_script_file(
            cancel,
            file,
            &norm,
            ext,
            raw_text,
            text,
            &cleaned,
            game_index,
            texture_resolver,
            options,
            purpose,
            scan,
        );
    } else {
        check_script_syntax_for_purpose(file, raw_text, &cleaned, purpose, &mut scan.reporter);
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
                raw_text,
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
            raw_text,
            &cleaned,
            game_index,
            options,
            purpose,
            &mut scan.reporter,
        );
        cancel.check()?;
        check_unresolved_generation_markers_for_purpose(
            file,
            raw_text,
            options,
            purpose,
            &mut scan.reporter,
        );
    }
    cancel.check()?;
    local.capture_sites(file, raw_text, &cleaned, game_index, cancel)?;
    combined.merge(local.intern(id), cancel)?;

    Ok(())
}

#[cfg(test)]
mod parity {
    use super::*;
    fn differences(a: &ValidationScan, b: &ValidationScan) -> Vec<&'static str> {
        let mut delta = Vec::new();
        macro_rules! compare{($($k:ident),*)=>{$(if a.$k!=b.$k{delta.push(stringify!($k));})*}}
        compare!(
            ids,
            namespaces,
            localisation_refs,
            optional_localisation_refs,
            gfx_refs,
            idea_picture_refs,
            event_picture_refs,
            tag_refs,
            focus_refs,
            local_focus_ids,
            sites
        );
        macro_rules! data{($($k:ident),*)=>{$(if a.game_data_refs.$k!=b.game_data_refs.$k{delta.push(stringify!($k));})*}}
        data!(
            buildings,
            building_levels,
            resources,
            ideologies,
            traits,
            advisor_slots,
            equipment,
            technologies,
            technology_categories,
            sub_units,
            wargoal_types,
            modifiers,
            ideas,
            dynamic_modifiers,
            dynamic_modifier_variables
        );
        if a.reporter.errors.iter().ne(b.reporter.errors.iter())
            || a.reporter.warnings.iter().ne(b.reporter.warnings.iter())
        {
            delta.push("messages");
        }

        delta
    }

    #[test]
    fn borrowed_inventory_matches_legacy_and_uses_one_file_id() {
        let path = Path::new("mod/common/scripted_effects/example.txt");
        let source="example = { set_variable = { target_state:owner = USA } meta_effect = { text = { ideology = [IDEOLOGY] traits = { first_trait second_trait } } }
 add_building_construction = { type = arms_factory level = 3 }
 add_ideas = missing_idea # ignored
}";
        let options = ValidationOptions::default();
        let resolver = ValidationTextureResolver::Overlay(&BTreeMap::new());
        let mut a = ValidationScan::default();
        let mut b = ValidationScan::default();
        let id = FileId(42);
        assert!(super::super::fused::scan(
            path,
            id,
            &slash_path(path),
            source,
            None,
            options,
            ValidationPurpose::Authoring,
            &NeverCancel,
            &mut a
        )
        .unwrap());
        legacy_script(
            path,
            source,
            id,
            "txt",
            source.len() as u64,
            None,
            &resolver,
            options,
            ValidationPurpose::Authoring,
            &NeverCancel,
            &mut b,
        )
        .unwrap();
        assert!(differences(&a, &b).is_empty());
        assert_eq!(a.tag_refs["USA"], BTreeSet::from([id]));
        assert_eq!(a.game_data_refs.building_levels[0].path, id);
    }
    #[test]
    #[ignore = "optional local corpus differential, set HOI4SKILL_PARITY_ROOT"]
    fn compare_inventory() {
        let root = PathBuf::from(std::env::var_os("HOI4SKILL_PARITY_ROOT").unwrap());
        let files = collect_file_work_parallel(&root, &["txt"]).unwrap();
        let resolver = ValidationTextureResolver::new(&root, None).unwrap();
        let opts = ValidationOptions {
            strict_code_index: true,
        };
        let purpose = ValidationPurpose::Authoring;
        let mismatches = std::sync::atomic::AtomicUsize::new(0);
        let index = GameIndex {
            suppress_related_symbol_search: true,
            ..Default::default()
        };
        let index = ValidationIndex::single(&index);
        ordered_chunks(
            &files,
            &NeverCancel,
            |c| {
                for f in &files[c.start..c.end] {
                    let raw = fs::read(&f.path).unwrap();
                    let text = String::from_utf8_lossy(&raw);
                    let mut a = ValidationScan::default();
                    let mut b = ValidationScan::default();
                    let id = FileId(0);
                    if !super::super::fused::scan(
                        &f.path,
                        id,
                        &slash_path(&f.path),
                        &text,
                        Some(&index),
                        opts,
                        purpose,
                        &NeverCancel,
                        &mut a,
                    )? {
                        continue;
                    }
                    legacy_script(
                        &f.path,
                        &text,
                        id,
                        "txt",
                        raw.len() as u64,
                        Some(&index),
                        &resolver,
                        opts,
                        purpose,
                        &NeverCancel,
                        &mut b,
                    )?;
                    let delta = differences(&a, &b);
                    if !delta.is_empty()
                        && mismatches.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 120
                    {
                        eprintln!("differences {:?} {}", delta, f.path.display());
                    }
                }
                Ok(())
            },
            |_| Ok(()),
        )
        .unwrap();
        assert_eq!(mismatches.into_inner(), 0);
    }
}
