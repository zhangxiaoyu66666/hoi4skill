//! Project-level GFX audit for large mods.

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

#[derive(Clone)]
pub struct GfxIssue {
    pub classification: &'static str,
    pub id: String,
    pub files: Vec<String>,
    pub detail: Option<String>,
}

pub fn audit_gfx(root: &Path) -> Result<GfxAuditReport, String> {
    if !root.exists() {
        return Err(format!("{}: mod root does not exist", root.display()));
    }
    if !root.is_dir() {
        return Err(format!("{}: mod root is not a directory", root.display()));
    }
    gfx_audit_overlay(&FsSourceOverlay::new(root), false, &[], &NeverCancel)
        .map_err(|e| e.to_string())
}

pub fn audit_gfx_changed(root: &Path, changed_files: &[String]) -> Result<GfxAuditReport, String> {
    // The CLI may reuse parsed fragments. Texture lookup always uses the current
    // snapshot, including on the first run and after asset additions or deletions.
    let source = FsSourceOverlay::new(root);
    let filter = AuditFilter::new(true, changed_files).map_err(|e| e.to_string())?;
    let view = SourceView::new(root, &source, &NeverCancel).map_err(|e| e.to_string())?;
    let paths = view
        .files
        .iter()
        .map(|file| root.join(&file.path))
        .collect::<Vec<_>>();
    let fragments = load_gfx_fragments_for_audit(root, &paths, Some(&filter))?;
    gfx_audit_from(&view, &filter, Some(fragments.files)).map_err(|e| e.to_string())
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
    for entry in &view.files {
        cancel.check()?;
        let path = &entry.path;
        let key = path_key(path);
        if !is_gfx_fragment_source(path, &key) {
            continue;
        }
        let rel = slash_path(path);
        let fragment = if let Some(fragments) = cached.as_mut() {
            let Some(fragment) = fragments.remove(&rel) else {
                continue;
            };
            fragment
        } else {
            let text = view.text(&view.root.join(path))?;
            parse_gfx_fragment(path, &key, &text, cancel)?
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
                let bytes = view.source.read_prefix(path, 128, cancel)?;
                cancel.check()?;
                let problem = match probe_gui_image_bytes(path, &bytes) {
                    Ok(image) if image.width == 0 || image.height == 0 => {
                        Some("zero-sized texture".into())
                    }
                    Ok(_) => None,
                    Err(message) => Some(message),
                };
                if let Some(message) = problem {
                    invalid_textures.push(GfxIssue {
                        classification: "invalid_header",
                        id: slash_path(path),
                        files: vec![rel.clone(), slash_path(path)],
                        detail: Some(message),
                    });
                }
            }
        }
    }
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
    format!(
        "{{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"mod_root\": {},\n  \"input\": {},\n  \"input_kind\": {},\n  \"sprites_total\": {},\n  \"refs_total\": {},\n  \"image_files_total\": {},\n  \"missing_textures_count\": {},\n  \"invalid_textures_count\": {},\n  \"missing_sprites_count\": {},\n  \"orphan_sprites_count\": {},\n  \"unregistered_images_count\": {},\n  \"changed_files\": {},\n  \"missing_textures\": {},\n  \"invalid_textures\": {},\n  \"missing_sprites\": {},\n  \"orphan_sprites\": {},\n  \"unregistered_images\": {}\n}}\n",
        json_str(&resolved.root.display().to_string()),
        json_str(&resolved.input.display().to_string()),
        json_str(&resolved.input_kind),
        report.sprites_total,
        report.refs_total,
        report.image_files_total,
        report.missing_textures.len(),
        report.invalid_textures.len(),
        report.missing_sprites.len(),
        report.orphan_sprites.len(),
        report.unregistered_images.len(),
        json_array(changed_files),
        gfx_issues_json(&report.missing_textures, max_items),
        gfx_issues_json(&report.invalid_textures, max_items),
        gfx_issues_json(&report.missing_sprites, max_items),
        gfx_issues_json(&report.orphan_sprites, max_items),
        gfx_issues_json(&report.unregistered_images, max_items)
    )
}

fn gfx_issues_json(issues: &[GfxIssue], max_items: usize) -> String {
    format!(
        "[{}]",
        issues
            .iter()
            .take(max_items)
            .map(|issue| {
                format!(
                    "{{\"classification\": {}, \"id\": {}, \"files\": {}, \"detail\": {}}}",
                    json_str(issue.classification),
                    json_str(&issue.id),
                    json_array(&issue.files),
                    json_optional_str(issue.detail.as_deref())
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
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
