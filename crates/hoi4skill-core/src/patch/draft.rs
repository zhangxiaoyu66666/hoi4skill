//! A request-local view of project files and pending writes. Never publishes
//! its cache. Inherited entries can influence naming but are never edited.
use super::*;
use crate::{collect_files, slash_path, NeverCancel, SourceFile};
use std::{fs, sync::Arc};

pub(crate) struct Draft<'a> {
    root: PathBuf,
    source: Option<&'a dyn SourceOverlay>,
    cancel: &'a dyn CancelProbe,
    files: BTreeMap<String, SourceFile>,
    dirs: BTreeMap<PathBuf, Vec<PathBuf>>,
    originals: BTreeMap<PathBuf, Option<Arc<[u8]>>>,
    writes: BTreeMap<PathBuf, Option<Vec<u8>>>,
}

impl<'a> Draft<'a> {
    // Path-only legacy writers can target a directory that the transaction
    // itself must create (and remove again on rollback).
    #[cfg(any(test, feature = "cli-workflows"))]
    pub(crate) fn for_file(path: &Path) -> Self {
        Self::disk(
            path.ancestors()
                .skip(1)
                .find(|ancestor| ancestor.is_dir())
                .unwrap_or(Path::new("")),
        )
    }

    pub(crate) fn disk(root: &Path) -> Self {
        Self {
            root: root.into(),
            source: None,
            cancel: &NeverCancel,
            files: BTreeMap::new(),
            dirs: BTreeMap::new(),
            originals: BTreeMap::new(),
            writes: BTreeMap::new(),
        }
    }
    pub(crate) fn memory(
        source: &'a dyn SourceOverlay,
        cancel: &'a dyn CancelProbe,
    ) -> EngineResult<Self> {
        let mut draft = Self::disk(Path::new(""));
        draft.cancel = cancel;
        draft.source = Some(source);
        for file in source.files(cancel)? {
            cancel.check()?;
            draft.files.insert(path_key(&file.path), file);
        }
        Ok(draft)
    }

    pub(crate) fn cancel(&self) -> &'a dyn CancelProbe {
        self.cancel
    }
    pub(crate) fn is_disk(&self) -> bool {
        self.source.is_none()
    }
    pub(crate) fn exists(&self, path: &Path) -> bool {
        if let Some(v) = self.writes.get(path) {
            return v.is_some();
        }
        if self.source.is_none() {
            return path.exists();
        }
        self.files
            .get(&path_key(path))
            .is_some_and(|f| f.layer == SourceLayer::ProjectMod)
            || self.is_dir(path)
    }
    pub(crate) fn is_dir(&self, path: &Path) -> bool {
        if self.source.is_none() {
            return path.is_dir();
        }
        self.files.values().any(|f| {
            f.layer == SourceLayer::ProjectMod && f.path != path && f.path.starts_with(path)
        })
    }
    pub(crate) fn inherited(&self, path: &Path) -> bool {
        self.files
            .get(&path_key(path))
            .is_some_and(|f| f.layer != SourceLayer::ProjectMod)
    }
    pub(crate) fn list(&mut self, dir: &Path) -> EngineResult<Vec<PathBuf>> {
        self.cancel.check()?;
        if let Some(files) = self.dirs.get(dir) {
            return Ok(files.clone());
        }
        let mut files = if self.source.is_some() {
            self.files
                .values()
                .filter(|f| f.layer == SourceLayer::ProjectMod && f.path.starts_with(dir))
                .map(|f| f.path.clone())
                .collect()
        } else if let Some((_, all)) = self.dirs.iter().find(|(parent, _)| dir.starts_with(parent))
        {
            all.iter().filter(|f| f.starts_with(dir)).cloned().collect()
        } else {
            collect_files(dir)?
        };
        files.sort();
        self.dirs.insert(dir.into(), files.clone());
        Ok(files)
    }

    fn original(&mut self, path: &Path) -> EngineResult<Option<Arc<[u8]>>> {
        self.cancel.check()?;
        if let Some(bytes) = self.originals.get(path) {
            return Ok(bytes.clone());
        }
        let bytes = if let Some(source) = self.source {
            match self.files.get(&path_key(path)) {
                Some(f) if f.layer == SourceLayer::ProjectMod => {
                    Some(source.read(&f.path, self.cancel)?)
                }
                Some(_) => {
                    return Err(EngineError::Analysis(format!(
                        "inherited patch target: {}",
                        path.display()
                    )))
                }
                None => None,
            }
        } else {
            match fs::read(path) {
                Ok(bytes) => Some(Arc::from(bytes)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => {
                    return Err(EngineError::Read {
                        path: path.into(),
                        message: e.to_string(),
                    })
                }
            }
        };
        self.originals.insert(path.into(), bytes.clone());
        Ok(bytes)
    }
    pub(crate) fn text(&mut self, path: &Path) -> EngineResult<String> {
        let bytes = if let Some(v) = self.writes.get(path) {
            v.as_deref().map(Arc::from)
        } else {
            self.original(path)?
        };
        let bytes = bytes.ok_or_else(|| EngineError::Read {
            path: path.into(),
            message: "missing file".into(),
        })?;
        Ok(crate::source::decode_text(&bytes))
    }
    pub(crate) fn write(&mut self, path: &Path, text: String) -> EngineResult<()> {
        let original = self.original(path)?;
        let mut bytes = text.into_bytes();
        if let Some(before) = original {
            std::str::from_utf8(&before).map_err(|e| format!("{}: {e}", path.display()))?;
            if before.starts_with(b"\xef\xbb\xbf") && !bytes.starts_with(b"\xef\xbb\xbf") {
                bytes.splice(..0, [0xef, 0xbb, 0xbf]);
            }
        }
        self.writes.insert(path.into(), Some(bytes));
        Ok(())
    }
    pub(crate) fn rename(&mut self, from: &Path, to: &Path) -> EngineResult<()> {
        if self.original(to)?.is_some() {
            return Err(EngineError::Analysis(format!("occupied {}", to.display())));
        }
        let original = self
            .original(from)?
            .ok_or_else(|| format!("missing {}", from.display()))?;
        self.writes.insert(from.into(), None);
        self.writes.insert(to.into(), Some(original.to_vec()));
        Ok(())
    }
    pub(crate) fn finish(self) -> EngineResult<PatchSet> {
        self.cancel.check()?;
        let mut edits = Vec::new();
        for (target, after) in self.writes {
            let before = self.originals[&target].as_deref();
            if before == after.as_deref() {
                continue;
            }
            let relative = target
                .strip_prefix(&self.root)
                .map_err(|_| EngineError::InvalidPath(target.clone()))?;
            let path = safe_path(relative)?;
            let name = slash_path(&path);
            edits.push(match (before, after) {
                (None, Some(bytes)) => FileEdit::Create {
                    path,
                    bytes,
                    summary: format!("Create {name}"),
                },
                (Some(old), Some(bytes)) => FileEdit::Replace {
                    path,
                    before: old.to_vec(),
                    bytes,
                    summary: format!("Update {name}"),
                },
                (Some(old), None) => FileEdit::Delete {
                    path,
                    before: old.to_vec(),
                    summary: format!("Remove {name}"),
                },
                (None, None) => continue,
            });
        }
        let patch = PatchSet { edits };
        patch.ordered()?;
        Ok(patch)
    }
    #[cfg(any(test, feature = "cli-workflows"))]
    pub(crate) fn commit(self) -> EngineResult<Vec<PathBuf>> {
        let root = if self.root.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            self.root.clone()
        };
        self.finish()
            .and_then(|p| p.commit_to_disk(&root, &NeverCancel))
            .map(|files| files.into_iter().map(|p| root.join(p)).collect())
    }
}
