use super::*;

#[cfg(feature = "cli-workflows")]
pub fn check_sprite_textures(
    root: &Path,
    path: &Path,
    text: &str,
    game_index: Option<&GameIndex>,
    reporter: &mut Reporter,
) {
    let resolver = match ValidationTextureResolver::new(root, game_index) {
        Ok(resolver) => resolver,
        Err(error) => {
            reporter.emit("error", "gfx", Site::file(path), error.to_string());
            return;
        }
    };
    let mut textures = TextureUses::new();
    check_sprite_textures_with_resolver(
        &resolver,
        path,
        text,
        &strip_comments(text.trim_start_matches('\u{feff}')),
        &mut BTreeSet::new(),
        &mut textures,
        reporter,
    );
    if let Err(error) = check_headers(None, &NeverCancel, textures, reporter) {
        reporter.emit("error", "gfx", Site::file(path), error.to_string());
    }
}

#[cfg(feature = "cli-workflows")]
pub fn resolve_texture_in_indexed_roots(
    root: &Path,
    texturefile: &str,
    game_index: Option<&GameIndex>,
) -> Option<PathBuf> {
    ValidationTextureResolver::new(root, game_index)
        .ok()?
        .resolve(texturefile)
}

pub(super) enum ValidationTextureResolver<'a> {
    Disk(LayeredSourcePlan),
    Overlay(&'a BTreeMap<String, PathBuf>),
}

impl ValidationTextureResolver<'_> {
    pub(super) fn new(root: &Path, game_index: Option<&GameIndex>) -> EngineResult<Self> {
        let mut roots = game_index
            .map(|index| index.indexed_roots.clone())
            .unwrap_or_default();
        roots.retain(|indexed| !slash_path(indexed).eq_ignore_ascii_case(&slash_path(root)));
        roots.push(root.to_path_buf());
        Ok(Self::Disk(LayeredSourcePlan::from_roots(&roots)?))
    }

    fn resolve(&self, texturefile: &str) -> Option<PathBuf> {
        let relative = normalize_replace_path(texturefile);
        let plan = match self {
            Self::Disk(plan) => plan,
            Self::Overlay(assets) => return assets.get(&relative.to_ascii_lowercase()).cloned(),
        };
        (0..plan.layers().len()).rev().find_map(|layer_index| {
            if !plan.is_visible(layer_index, &relative) {
                return None;
            }
            resolve_texture(&plan.layers()[layer_index].root, texturefile)
        })
    }

    pub(super) fn resolve_from(&self, source: &Path, texturefile: &str) -> Option<PathBuf> {
        if let Some(package_root) = self.package_root_for_source(source) {
            if let Some(resolved) = resolve_texture(&package_root, texturefile) {
                return Some(resolved);
            }
        }
        self.resolve(texturefile)
    }

    fn package_root_for_source(&self, source: &Path) -> Option<PathBuf> {
        let Self::Disk(plan) = self else {
            return None;
        };
        for layer in plan.layers() {
            let Ok(relative) = source.strip_prefix(&layer.root) else {
                continue;
            };
            let mut components = relative.components();
            let Some(container_component) = components.next() else {
                continue;
            };
            let container = container_component.as_os_str().to_string_lossy();
            if !container.eq_ignore_ascii_case("dlc")
                && !container.eq_ignore_ascii_case("integrated_dlc")
            {
                continue;
            }
            let Some(package_component) = components.next() else {
                continue;
            };
            let package = package_component.as_os_str();
            return Some(layer.root.join(container.as_ref()).join(package));
        }
        None
    }
}

pub fn collect_sprite_names(text: &str, sprite_names: &mut BTreeSet<String>) {
    for block in named_gfx_type_blocks(text) {
        if let Some(name) = block_assignment(&block, "name") {
            sprite_names.insert(name);
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_gfx_refs(path: &Path, text: &str, refs: &mut BTreeMap<String, BTreeSet<PathBuf>>) {
    if !text.contains("GFX_") {
        return;
    }
    let cleaned = strip_comments(text);
    collect_gfx_refs_cleaned(path, &cleaned, refs);
}

pub(super) fn collect_gfx_refs_cleaned(
    path: &Path,
    cleaned: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
) {
    if !cleaned.contains("GFX_") {
        return;
    }
    for token in token_candidates(cleaned) {
        if token.starts_with("GFX_") && !token.ends_with('_') {
            refs.entry(token.to_string())
                .or_default()
                .insert(path.to_path_buf());
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_idea_picture_refs(
    path: &Path,
    text: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    reporter: &mut Reporter,
) {
    let cleaned = strip_comments(text);
    collect_idea_picture_refs_cleaned(path, &cleaned, refs, reporter);
}

pub(super) fn collect_idea_picture_refs_cleaned(
    path: &Path,
    cleaned: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    _reporter: &mut Reporter,
) {
    if !slash_path(path).contains("/common/ideas/") {
        return;
    }
    for picture in assignment_values_in_text(cleaned, "picture") {
        let picture = picture.trim_matches('"');
        if is_reference_identifier(picture) {
            refs.entry(picture.to_string())
                .or_default()
                .insert(path.to_path_buf());
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_event_picture_refs(
    path: &Path,
    text: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
) {
    let cleaned = strip_comments(text);
    collect_event_picture_refs_cleaned(path, &cleaned, refs);
}

pub(super) fn collect_event_picture_refs_cleaned(
    path: &Path,
    cleaned: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
) {
    if !slash_path(path).contains("/events/") {
        return;
    }
    for block in event_blocks(cleaned) {
        let Some(picture) = block_assignment(&block, "picture") else {
            continue;
        };
        let picture = picture.trim_matches('"');
        if is_reference_identifier(picture) {
            refs.entry(picture.to_string())
                .or_default()
                .insert(path.to_path_buf());
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_country_tag_refs(
    path: &Path,
    text: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
) {
    let cleaned = strip_comments(text);
    collect_country_tag_refs_cleaned(path, &cleaned, refs);
}

pub(super) const COUNTRY_FIELDS: [&str; 5] =
    ["tag", "original_tag", "owner", "controller", "add_core_of"];
pub(super) const FOCUS_FIELDS: [&str; 2] = ["focus", "relative_position_id"];

pub(super) fn collect_country_tag_refs_cleaned(
    path: &Path,
    cleaned: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
) {
    let norm = slash_path(path);
    if !(norm.contains("/common/")
        || norm.contains("/events/")
        || norm.contains("/history/")
        || norm.ends_with(".txt")
        || norm.ends_with(".mod"))
    {
        return;
    }
    for key in COUNTRY_FIELDS {
        for value in assignment_values_in_text(cleaned, key) {
            if looks_like_tag(&value) {
                refs.entry(value).or_default().insert(path.to_path_buf());
            }
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_focus_refs(
    path: &Path,
    text: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    local_ids: &mut BTreeSet<String>,
) {
    let cleaned = strip_comments(text);
    collect_focus_refs_cleaned(path, &cleaned, refs, local_ids);
}

pub(super) fn collect_focus_refs_cleaned(
    path: &Path,
    cleaned: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    local_ids: &mut BTreeSet<String>,
) {
    let norm = slash_path(path);
    if !norm.contains("/common/national_focus/") {
        return;
    }
    let [focus_key, position_key] = FOCUS_FIELDS;
    for block in blocks_named(cleaned, focus_key) {
        if let Some(id) = block_assignment(&block, "id") {
            local_ids.insert(id.clone());
        }
        for prerequisite in blocks_named(&block, "prerequisite") {
            for value in assignment_values_in_text(&prerequisite, focus_key) {
                if is_reference_identifier(&value) {
                    add_ref(refs, &value, path);
                }
            }
        }
        for mutual in blocks_named(&block, "mutually_exclusive") {
            for value in assignment_values_in_text(&mutual, focus_key) {
                if is_reference_identifier(&value) {
                    add_ref(refs, &value, path);
                }
            }
        }
        if let Some(relative_id) = direct_assignment_value(&block, position_key) {
            if is_reference_identifier(relative_id) {
                add_ref(refs, relative_id, path);
            }
        }
    }
}
