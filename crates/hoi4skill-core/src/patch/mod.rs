//! Reviewed changes relative to a project root. Recheck the old bytes before
//! preview or commit, even when a patch came from an untrusted JSON document.
use crate::source::{path_key, virtual_path};
use crate::{
    CancelProbe, EngineError, EngineResult, MemorySourceOverlay, SourceLayer, SourceOverlay,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

mod disk;
mod draft;
pub(crate) use draft::Draft;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FileEdit {
    Create {
        path: PathBuf,
        bytes: Vec<u8>,
        summary: String,
    },
    Replace {
        path: PathBuf,
        before: Vec<u8>,
        bytes: Vec<u8>,
        summary: String,
    },
    Delete {
        path: PathBuf,
        before: Vec<u8>,
        summary: String,
    },
}
impl FileEdit {
    pub fn path(&self) -> &Path {
        match self {
            Self::Create { path, .. } | Self::Replace { path, .. } | Self::Delete { path, .. } => {
                path
            }
        }
    }
    pub fn before(&self) -> Option<&[u8]> {
        match self {
            Self::Create { .. } => None,
            Self::Replace { before, .. } | Self::Delete { before, .. } => Some(before),
        }
    }
    pub fn after(&self) -> Option<&[u8]> {
        match self {
            Self::Create { bytes, .. } | Self::Replace { bytes, .. } => Some(bytes),
            Self::Delete { .. } => None,
        }
    }
    fn verify(&self, actual: Option<&[u8]>) -> EngineResult<()> {
        if self.before() != actual {
            return Err(EngineError::Analysis(format!(
                "patch conflict: {}",
                self.path().display()
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchSet {
    pub edits: Vec<FileEdit>,
}

fn safe_path(path: &Path) -> EngineResult<PathBuf> {
    let p = virtual_path(path)?;
    for component in p.iter() {
        let name = component.to_string_lossy();
        let stem = name
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        if name.ends_with([' ', '.'])
            || name.chars().any(char::is_control)
            || matches!(&*stem, "CON" | "NUL" | "PRN" | "AUX")
            || name.eq_ignore_ascii_case(".git")
            || ((stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.len() == 4
                && stem.as_bytes()[3].is_ascii_digit())
        {
            return Err(EngineError::InvalidPath(path.into()));
        }
    }
    Ok(p)
}

pub struct PatchPreview {
    pub overlay: MemorySourceOverlay,
    pub snapshot: crate::IndexSnapshot,
    pub report: crate::Reporter,
}

impl PatchSet {
    /// Validate exactly the generation that would be committed.
    pub fn preview(
        &self,
        source: &MemorySourceOverlay,
        previous: &crate::IndexSnapshot,
        options: crate::ValidationOptions,
        purpose: crate::ValidationPurpose,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<PatchPreview> {
        let overlay = self.apply_to_overlay(source, cancel)?;
        let snapshot = previous.updated(&overlay, &self.changed_paths()?, cancel)?;
        let report =
            crate::validate_overlay(&overlay, &snapshot.index(), options, purpose, cancel)?;
        Ok(PatchPreview {
            overlay,
            snapshot,
            report,
        })
    }

    fn ordered(&self) -> EngineResult<Vec<(PathBuf, &FileEdit)>> {
        let mut paths = BTreeSet::new();
        let mut edits = Vec::new();
        for edit in &self.edits {
            let path = safe_path(edit.path())?;
            let key = path_key(&path);
            if !paths.insert(key) {
                return Err(EngineError::Analysis(format!(
                    "duplicate patch path: {}",
                    path.display()
                )));
            }
            edits.push((path, edit));
        }
        for (path, _) in &edits {
            if path
                .ancestors()
                .skip(1)
                .any(|p| paths.contains(&path_key(p)))
            {
                return Err(EngineError::Analysis(format!(
                    "patch file/directory conflict: {}",
                    path.display()
                )));
            }
        }
        edits.sort_by_cached_key(|(p, _)| path_key(p));
        Ok(edits)
    }

    pub fn changed_paths(&self) -> EngineResult<Vec<PathBuf>> {
        Ok(self.ordered()?.into_iter().map(|(p, _)| p).collect())
    }

    pub fn unified_diff(&self) -> EngineResult<String> {
        let mut result = String::new();
        for (path, edit) in self.ordered()? {
            let name = crate::slash_path(&path);
            let old = edit
                .before()
                .map_or_else(|| "/dev/null".into(), |_| format!("a/{name}"));
            let new = edit
                .after()
                .map_or_else(|| "/dev/null".into(), |_| format!("b/{name}"));
            let before = std::str::from_utf8(edit.before().unwrap_or_default());
            let after = std::str::from_utf8(edit.after().unwrap_or_default());
            if let (Ok(a), Ok(b)) = (before, after) {
                let patch = diffy::DiffOptions::new()
                    .set_original_filename(old)
                    .set_modified_filename(new)
                    .create_patch(a, b);
                result.push_str(&patch.to_string());
            } else {
                result.push_str(&format!("Binary files {old} and {new} differ\n"));
            }
        }
        Ok(result)
    }

    /// Return a new generation. Cancellation or a stale edit leaves the input intact.
    pub fn apply_to_overlay(
        &self,
        source: &MemorySourceOverlay,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<MemorySourceOverlay> {
        cancel.check()?;
        let files: BTreeMap<_, _> = source
            .files(cancel)?
            .into_iter()
            .map(|f| (path_key(&f.path), f))
            .collect();
        let mut out = source.clone();
        for (path, edit) in self.ordered()? {
            cancel.check()?;
            let actual = match files.get(&path_key(&path)) {
                Some(f) if f.layer == SourceLayer::ProjectMod => {
                    Some(source.read(&f.path, cancel)?)
                }
                Some(_) => {
                    return Err(EngineError::Analysis(format!(
                        "inherited patch target: {}",
                        path.display()
                    )))
                }
                None => None,
            };
            edit.verify(actual.as_deref())?;
            if let Some(bytes) = edit.after() {
                out.insert_bytes(SourceLayer::ProjectMod, path, bytes.to_vec())?;
            } else {
                out.remove(path)?;
            }
        }
        cancel.check()?;
        Ok(out)
    }
}
