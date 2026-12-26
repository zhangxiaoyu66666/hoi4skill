//! Project-level GFX audit for large mods.

use crate::json::page;
use crate::*;

#[derive(Default)]
pub struct GfxAuditReport {
    pub sprites_total: usize,
    pub refs_total: usize,
    pub image_files_total: usize,
    pub missing_textures: Vec<GfxIssue>,
    pub invalid_textures: Vec<GfxIssue>,
    pub missing_sprites: Vec<GfxIssue>,
    pub orphan_sprites: Vec<GfxIssue>,
    pub unregistered_images: Vec<GfxIssue>,
}

#[derive(Clone, serde::Serialize)]
pub struct GfxIssue {
    pub classification: &'static str,
    pub id: String,
    pub files: Vec<String>,
    pub detail: Option<String>,
}

#[cfg(feature = "cli-workflows")]
pub fn audit_gfx(root: &Path) -> EngineResult<GfxAuditReport> {
    if !root.exists() {
        return Err(EngineError::Analysis(format!(
            "{}: mod root does not exist",
            root.display()
        )));
    }
    if !root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "{}: mod root is not a directory",
            root.display()
        )));
    }
    gfx_audit_overlay(&FsSourceOverlay::new(root), false, &[], &NeverCancel)
}

#[cfg(feature = "cli-workflows")]
pub fn audit_gfx_changed(root: &Path, changed_files: &[String]) -> EngineResult<GfxAuditReport> {
    // The CLI may reuse parsed fragments. Texture lookup always uses the current
    // snapshot, including on the first run and after asset additions or deletions.
    let source = FsSourceOverlay::new(root);
    let filter = AuditFilter::new(true, changed_files)?;
    let view = SourceView::new(root, &source, &NeverCancel)?;
    let paths = view
        .files
        .iter()
        .map(|file| root.join(&file.path))
        .collect::<Vec<_>>();
    let fragments = load_gfx_fragments_for_audit(root, &paths, Some(&filter))?;
    gfx_audit_from(&view, &filter, Some(fragments.files))
}

/// Audit references across all layers. A changed texture also selects its registrations.
/// Missing files and malformed headers are separate findings.
pub fn gfx_audit_overlay(
    source: &dyn SourceOverlay,
    changed_only: bool,
    changed: &[String],
    cancel: &dyn CancelProbe,
) -> EngineResult<GfxAuditReport> {
    cancel.check()?;
    let filter = AuditFilter::new(changed_only, changed)?;
    let view = SourceView::new(Path::new("."), source, cancel)?;
    gfx_audit_from(&view, &filter, None)
}

fn gfx_audit_from(
    view: &SourceView<'_>,
    filter: &AuditFilter,
    mut cached: Option<BTreeMap<String, GfxFileFragment>>,
) -> EngineResult<GfxAuditReport> {
    let cancel = view.cancel;
    let mut paths = BTreeMap::new();
    let mut image_files = BTreeSet::new();
    for entry in &view.files {
        cancel.check()?;
        let key = path_key(&entry.path);
        if is_gfx_image_path(&key) {
            image_files.insert(slash_path(&entry.path));
        }
        paths.insert(key, &entry.path);
    }
    let mut sprite_defs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut registered_textures = BTreeSet::new();
    let mut checked = BTreeSet::new();
    let mut raw_sprite_defs = BTreeSet::new();
    let mut missing_textures = Vec::new();
    let mut invalid_textures = Vec::new();
    let mut sprites_total = 0;
    let mut refs = BTreeMap::<String, BTreeSet<String>>::new();
    let use_cache = cached.is_some();
    let mut headers = Vec::new();
    view.chunks(
        |chunk| {
            let mut part = Vec::new();
            for entry in chunk {
                cancel.check()?;
                let path = &entry.path;
                let key = path_key(path);
                if !is_gfx_fragment_source(path, &key) {
                    continue;
                }
                let rel = slash_path(path);
                let fragment = if use_cache {
                    None
                } else {
                    let text = view.text(&view.root.join(path))?;
                    Some(parse_gfx_fragment(path, &key, &text, cancel)?)
                };
                part.push((rel, fragment));
            }
            Ok(part)
        },
        |part| {
            for (rel, parsed) in part {
                cancel.check()?;
                let Some(fragment) = parsed.or_else(|| cached.as_mut()?.remove(&rel)) else {
                    continue;
                };
                raw_sprite_defs.extend(fragment.raw_names);
                for sprite in fragment.refs {
                    if filter.changed_only() || !sprite.ends_with('_') {
                        refs.entry(sprite).or_default().insert(rel.clone());
                    }
                }
                for (name, texture) in fragment.sprites {
                    cancel.check()?;
                    sprites_total += 1;
                    if !name.is_empty() {
                        sprite_defs
                            .entry(name.clone())
                            .or_default()
                            .push(rel.clone());
                    }
                    if texture.is_empty() {
                        continue;
                    }
                    let normalized = normalize_texture_path(&texture);
                    let key = normalized.to_ascii_lowercase();
                    registered_textures.insert(key.clone());
                    if !filter.matches(&rel) && !filter.matches(&normalized) {
                        continue;
                    }
                    let Some(path) = paths.get(&key) else {
                        missing_textures.push(GfxIssue {
                            classification: "confirmed_missing",
                            id: name,
                            files: vec![rel.clone()],
                            detail: Some(normalized),
                        });
                        continue;
                    };
                    if checked.insert(key) {
                        headers.push((*path, rel.clone()));
                    }
                }
            }
            Ok(())
        },
    )?;
    ordered_slices(
        &headers,
        cancel,
        |_| 128,
        |chunk| {
            let mut problems = Vec::new();
            for (path, rel) in chunk {
                cancel.check()?;
                let bytes = view.source.read_prefix(path, 128, cancel)?;
                if let Some(message) = texture_header_problem(path, &bytes) {
                    problems.push(GfxIssue {
                        classification: "invalid_header",
                        id: slash_path(path),
                        files: vec![rel.clone(), slash_path(path)],
                        detail: Some(message),
                    });
                }
            }
            Ok(problems)
        },
        |part| {
            invalid_textures.extend(part);
            cancel.check()
        },
    )?;
    cancel.check()?;
    let missing_sprites = refs
        .iter()
        .filter(|(sprite, files)| {
            files.iter().any(|f| filter.matches(f))
                && !sprite_defs.contains_key(*sprite)
                && !is_known_vanilla_gfx(sprite)
        })
        .map(|(sprite, files)| GfxIssue {
            classification: if raw_sprite_defs.contains(sprite) {
                "parser_gap"
            } else {
                "confirmed_missing"
            },
            id: sprite.clone(),
            files: files.iter().cloned().collect(),
            detail: Some("referenced sprite has no local spriteType".to_string()),
        })
        .collect::<Vec<_>>();
    let orphan_sprites = sprite_defs
        .iter()
        .filter(|(sprite, files)| {
            files.iter().any(|f| filter.matches(f)) && !refs.contains_key(*sprite)
        })
        .map(|(sprite, files)| GfxIssue {
            classification: "confirmed_missing",
            id: sprite.clone(),
            files: files.clone(),
            detail: Some(
                "spriteType is registered but no local script reference was found".to_string(),
            ),
        })
        .collect::<Vec<_>>();
    let unregistered_images = image_files
        .iter()
        .filter(|image| {
            filter.matches(image) && !registered_textures.contains(&image.to_ascii_lowercase())
        })
        .map(|image| GfxIssue {
            classification: "confirmed_missing",
            id: image.clone(),
            files: vec![image.clone()],
            detail: Some(
                "image exists but no local spriteType texturefile references it".to_string(),
            ),
        })
        .collect::<Vec<_>>();

    cancel.check()?;
    Ok(GfxAuditReport {
        sprites_total,
        refs_total: refs.len(),
        image_files_total: image_files.len(),
        missing_textures,
        invalid_textures,
        missing_sprites,
        orphan_sprites,
        unregistered_images,
    })
}

pub fn gfx_audit_json(
    resolved: &ModRootResolution,
    report: &GfxAuditReport,
    changed_files: &[String],
    max_items: usize,
) -> String {
    #[derive(serde::Serialize)]
    struct Output<'a> {
        schema: &'static str,
        mod_root: String,
        input: String,
        input_kind: &'a str,
        sprites_total: usize,
        refs_total: usize,
        image_files_total: usize,
        missing_textures_count: usize,
        invalid_textures_count: usize,
        missing_sprites_count: usize,
        orphan_sprites_count: usize,
        unregistered_images_count: usize,
        changed_files: &'a [String],
        missing_textures: &'a [GfxIssue],
        invalid_textures: &'a [GfxIssue],
        missing_sprites: &'a [GfxIssue],
        orphan_sprites: &'a [GfxIssue],
        unregistered_images: &'a [GfxIssue],
    }
    crate::json::report_json(&Output {
        schema: "hoi4skill.gfx_audit.v1",
        mod_root: resolved.root.display().to_string(),
        input: resolved.input.display().to_string(),
        input_kind: &resolved.input_kind,
        sprites_total: report.sprites_total,
        refs_total: report.refs_total,
        image_files_total: report.image_files_total,
        missing_textures_count: report.missing_textures.len(),
        invalid_textures_count: report.invalid_textures.len(),
        missing_sprites_count: report.missing_sprites.len(),
        orphan_sprites_count: report.orphan_sprites.len(),
        unregistered_images_count: report.unregistered_images.len(),
        changed_files,
        missing_textures: page(&report.missing_textures, max_items),
        invalid_textures: page(&report.invalid_textures, max_items),
        missing_sprites: page(&report.missing_sprites, max_items),
        orphan_sprites: page(&report.orphan_sprites, max_items),
        unregistered_images: page(&report.unregistered_images, max_items),
    }) + "\n"
}

fn normalize_texture_path(texturefile: &str) -> String {
    texturefile
        .trim_matches('"')
        .replace('\\', "/")
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}
