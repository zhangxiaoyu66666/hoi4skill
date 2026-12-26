//! Persistent per-file GFX audit fragments for real changed-only analysis.

use crate::*;
use serde::{Deserialize, Serialize};
#[cfg(feature = "cli-workflows")]
use std::{collections::BTreeMap, fs, path::PathBuf, time::UNIX_EPOCH};
use std::{collections::BTreeSet, path::Path};

#[cfg(feature = "cli-workflows")]
const GFX_MANIFEST_SCHEMA: u32 = 4;

#[cfg(feature = "cli-workflows")]
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GfxFileStamp {
    len: u64,
    modified_ns: u128,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct GfxFileFragment {
    pub sprites: Vec<(String, String)>,
    pub raw_names: BTreeSet<String>,
    pub refs: BTreeSet<String>,
}

#[cfg(feature = "cli-workflows")]
#[derive(Default)]
pub struct GfxFragmentSet {
    pub files: BTreeMap<String, GfxFileFragment>,
    pub image_files_total: usize,
    pub changed_images: BTreeSet<String>,
}

#[cfg(feature = "cli-workflows")]
#[derive(Serialize, Deserialize)]
pub struct CachedGfxFileFragment {
    pub stamp: GfxFileStamp,
    pub fragment: GfxFileFragment,
}

#[cfg(feature = "cli-workflows")]
#[derive(Default, Serialize, Deserialize)]
pub struct GfxManifest {
    pub schema: u32,
    pub root: String,
    pub files: BTreeMap<String, CachedGfxFileFragment>,
    pub image_files_total: usize,
    pub image_path_hashes: BTreeSet<u64>,
}

#[cfg(feature = "cli-workflows")]
pub fn load_gfx_fragments(root: &Path, files: &[PathBuf]) -> EngineResult<GfxFragmentSet> {
    load_gfx_fragments_for_audit(root, files, None)
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn load_gfx_fragments_for_audit(
    root: &Path,
    files: &[PathBuf],
    filter: Option<&AuditFilter>,
) -> EngineResult<GfxFragmentSet> {
    let path = gfx_manifest_path(root);
    let root_key = slash_path(root);
    let mut previous_manifest = read_manifest(&path)
        .filter(|manifest| manifest.schema == GFX_MANIFEST_SCHEMA && manifest.root == root_key);
    let mut changed = previous_manifest.is_none();
    let old_images = previous_manifest
        .as_mut()
        .map(|m| std::mem::take(&mut m.image_path_hashes));
    let mut previous = previous_manifest
        .map(|manifest| manifest.files)
        .unwrap_or_default();
    let mut next = BTreeMap::new();
    let mut image_files_total = 0usize;
    let mut image_path_hashes = BTreeSet::new();
    for file in files {
        let relative = rel_slash(root, file);
        if is_gfx_image_path(&relative) {
            image_files_total += 1;
            image_path_hashes.insert(stable_gfx_path_hash(&relative));
            continue;
        }
        if !is_gfx_fragment_source(file, &relative) {
            continue;
        }
        let stamp = gfx_file_stamp(file)?;
        let entry = if let Some(entry) = previous
            .remove(&relative)
            .filter(|entry| entry.stamp == stamp && !filter.is_some_and(|f| f.matches(&relative)))
        {
            entry
        } else {
            changed = true;
            CachedGfxFileFragment {
                stamp,
                fragment: parse_gfx_file_fragment(root, file)?,
            }
        };
        // Cache negative results too, so unchanged scripts without GFX references are not reparsed.
        next.insert(relative, entry);
    }
    changed |= !previous.is_empty() || old_images.as_ref() != Some(&image_path_hashes);
    if changed {
        let manifest = GfxManifest {
            schema: GFX_MANIFEST_SCHEMA,
            root: root_key,
            files: next,
            image_files_total,
            image_path_hashes,
        };
        let _ = write_manifest_atomic(&path, &manifest);
        return Ok(fragment_set_from_manifest(manifest));
    }
    Ok(GfxFragmentSet {
        files: next
            .into_iter()
            .map(|(relative, entry)| (relative, entry.fragment))
            .collect(),
        image_files_total,
        changed_images: BTreeSet::new(),
    })
}

#[cfg(feature = "cli-workflows")]
pub fn load_changed_gfx_fragments(
    root: &Path,
    changed_files: &[String],
) -> EngineResult<GfxFragmentSet> {
    let path = gfx_manifest_path(root);
    let root_key = slash_path(root);
    let mut manifest = read_manifest(&path)
        .filter(|manifest| manifest.schema == GFX_MANIFEST_SCHEMA && manifest.root == root_key)
        .unwrap_or_default();
    if manifest.files.is_empty() {
        let files = collect_files(root)?;
        return load_gfx_fragments(root, &files);
    }
    let mut changed = false;
    let mut changed_images = BTreeSet::new();
    for relative in changed_files {
        let normalized = slash_path(Path::new(relative));
        let file = root.join(normalized.replace('/', "\\"));
        if is_gfx_image_path(&normalized) {
            let image_hash = stable_gfx_path_hash(&normalized);
            let existed = manifest.image_path_hashes.contains(&image_hash);
            let exists = file.is_file();
            if exists && !existed {
                manifest.image_path_hashes.insert(image_hash);
                manifest.image_files_total += 1;
                changed = true;
            } else if !exists && existed {
                manifest.image_path_hashes.remove(&image_hash);
                manifest.image_files_total = manifest.image_files_total.saturating_sub(1);
                changed = true;
            }
            changed_images.insert(normalized);
            continue;
        }
        if !is_gfx_fragment_source(&file, &normalized) {
            continue;
        }
        if file.is_file() {
            let stamp = gfx_file_stamp(&file)?;
            let needs_refresh = manifest
                .files
                .get(&normalized)
                .is_none_or(|entry| entry.stamp != stamp);
            if needs_refresh {
                manifest.files.insert(
                    normalized,
                    CachedGfxFileFragment {
                        stamp,
                        fragment: parse_gfx_file_fragment(root, &file)?,
                    },
                );
                changed = true;
            }
        } else {
            changed |= manifest.files.remove(&normalized).is_some();
        }
    }
    if changed {
        let _ = write_manifest_atomic(&path, &manifest);
    }
    let mut set = fragment_set_from_manifest(manifest);
    set.changed_images = changed_images;
    Ok(set)
}

#[cfg(feature = "cli-workflows")]
fn fragment_set_from_manifest(manifest: GfxManifest) -> GfxFragmentSet {
    GfxFragmentSet {
        files: manifest
            .files
            .into_iter()
            .map(|(relative, entry)| (relative, entry.fragment))
            .collect(),
        image_files_total: manifest.image_files_total,
        changed_images: BTreeSet::new(),
    }
}

pub(crate) fn is_gfx_fragment_source(file: &Path, relative: &str) -> bool {
    let ext = file
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    (relative.to_ascii_lowercase().starts_with("interface/") && ext == "gfx")
        || matches!(ext.as_str(), "txt" | "gui" | "asset")
}

pub(crate) fn is_gfx_image_path(relative: &str) -> bool {
    let ext = Path::new(relative)
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    relative.starts_with("gfx/") && matches!(ext.as_str(), "dds" | "png" | "tga")
}

#[cfg(feature = "cli-workflows")]
fn parse_gfx_file_fragment(root: &Path, file: &Path) -> EngineResult<GfxFileFragment> {
    let relative = rel_slash(root, file);
    let bytes = FsSourceOverlay::new(root).read(Path::new(&relative), &NeverCancel)?;
    parse_gfx_fragment(
        file,
        &relative.to_ascii_lowercase(),
        &decode_text(&bytes),
        &NeverCancel,
    )
}

pub(crate) fn parse_gfx_fragment(
    file: &Path,
    relative: &str,
    text: &str,
    cancel: &dyn CancelProbe,
) -> EngineResult<GfxFileFragment> {
    let ext = file
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut fragment = GfxFileFragment::default();
    if relative.starts_with("interface/") && ext == "gfx" {
        let cleaned = strip_comments_checked(text, cancel)?;
        fragment.raw_names = raw_gfx_name_assignments_cleaned(&cleaned);
        for block in named_gfx_type_blocks_checked(cleaned, cancel)? {
            cancel.check()?;
            let name = block_assignment(&block, "name").unwrap_or_default();
            let texture = gfx_texturefile_assignment(&block).unwrap_or_default();
            if !name.is_empty() || !texture.is_empty() {
                fragment.sprites.push((name, texture));
            }
        }
    } else if matches!(ext.as_str(), "txt" | "gui" | "asset") && text.contains("GFX_") {
        let cleaned = strip_comments_checked(text, cancel)?;
        fragment.refs.extend(
            token_candidates(&cleaned)
                .into_iter()
                .filter(|token| token.starts_with("GFX_"))
                .map(str::to_string),
        );
    }
    Ok(fragment)
}

#[cfg(feature = "cli-workflows")]
fn gfx_file_stamp(path: &Path) -> EngineResult<GfxFileStamp> {
    let metadata =
        fs::metadata(path).map_err(|error| format!("metadata {}: {error}", path.display()))?;
    let modified_ns = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    Ok(GfxFileStamp {
        len: metadata.len(),
        modified_ns,
    })
}

#[cfg(feature = "cli-workflows")]
fn gfx_manifest_path(root: &Path) -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("hoi4skill")
        .join("cache")
        .join("gfx-manifest-v4");
    base.join(format!(
        "{:016x}.bin",
        stable_gfx_path_hash(&slash_path(root))
    ))
}

#[cfg(feature = "cli-workflows")]
fn stable_gfx_path_hash(value: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in value.to_ascii_lowercase().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(feature = "cli-workflows")]
fn read_manifest(path: &Path) -> Option<GfxManifest> {
    let mut file = fs::File::open(path).ok()?;
    bincode::serde::decode_from_std_read(&mut file, bincode::config::standard()).ok()
}

#[cfg(feature = "cli-workflows")]
fn write_manifest_atomic(path: &Path, manifest: &GfxManifest) -> EngineResult<()> {
    let parent = path
        .parent()
        .ok_or_else(|| "GFX manifest path has no parent".to_string())?;
    fs::create_dir_all(parent).map_err(|error| format!("create {}: {error}", parent.display()))?;
    let temporary = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut file = fs::File::create(&temporary)
        .map_err(|error| format!("create {}: {error}", temporary.display()))?;
    bincode::serde::encode_into_std_write(manifest, &mut file, bincode::config::standard())
        .map_err(|error| format!("serialize {}: {error}", temporary.display()))?;
    if path.exists() {
        fs::remove_file(path).map_err(|error| format!("replace {}: {error}", path.display()))?;
    }
    fs::rename(&temporary, path).map_err(|error| {
        EngineError::Analysis(format!(
            "rename {} to {}: {error}",
            temporary.display(),
            path.display()
        ))
    })
}
