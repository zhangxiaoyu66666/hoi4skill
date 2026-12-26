use super::*;
use std::{
    fs,
    io::{self, Write},
};

fn failure(path: &Path, e: io::Error) -> EngineError {
    EngineError::Analysis(format!("patch {}: {e}", path.display()))
}

fn check_target(root: &Path, relative: &Path, edit: &FileEdit) -> EngineResult<()> {
    let mut current = root.to_path_buf();
    for name in relative {
        current.push(name);
        match fs::symlink_metadata(&current) {
            Ok(metadata) => {
                #[cfg(windows)]
                let link = {
                    use std::os::windows::fs::MetadataExt;
                    metadata.file_attributes() & 0x400 != 0
                };
                #[cfg(not(windows))]
                let link = metadata.is_symlink();
                if link || (current == root.join(relative) && !metadata.is_file()) {
                    return Err(EngineError::InvalidPath(current));
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => return edit.verify(None),
            Err(e) => return Err(failure(&current, e)),
        }
    }
    let bytes = fs::read(&current).map_err(|e| failure(&current, e))?;
    edit.verify(Some(&bytes))
}

struct Change {
    target: PathBuf,
    backup: Option<PathBuf>,
    created: bool,
}

impl PatchSet {
    /// Local transaction with stale-input protection and reverse-order rollback.
    /// The caller must serialize writers to the same root. This is not a crash journal.
    pub fn commit_to_disk(
        &self,
        root: &Path,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Vec<PathBuf>> {
        self.commit_checked(root, cancel, || Ok(true))
    }

    pub(crate) fn commit_checked(
        &self,
        root: &Path,
        cancel: &dyn CancelProbe,
        check: impl FnOnce() -> EngineResult<bool>,
    ) -> EngineResult<Vec<PathBuf>> {
        cancel.check()?;
        let ordered = self.ordered()?;
        if ordered.is_empty() {
            check()?;
            return Ok(Vec::new());
        }
        let root = fs::canonicalize(root).map_err(|e| failure(root, e))?;
        for (path, edit) in &ordered {
            cancel.check()?;
            check_target(&root, path, edit)?;
        }
        let backup_dir = root.join(format!(
            ".hoi4skill-txn-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir(&backup_dir).map_err(|e| failure(&backup_dir, e))?;
        let mut journal = Vec::new();
        let mut directories = Vec::new();
        let result = (|| -> EngineResult<bool> {
            for (n, (path, edit)) in ordered.iter().enumerate() {
                cancel.check()?;
                let target = root.join(path);
                check_target(&root, path, edit)?;
                let mut parent = root.clone();
                for part in path.parent().expect("validated relative path") {
                    parent.push(part);
                    if !parent.is_dir() {
                        fs::create_dir(&parent).map_err(|e| failure(&parent, e))?;
                        directories.push(parent.clone());
                    }
                }
                let backup = if edit.before().is_some() {
                    let dest = backup_dir.join(format!("{n}.bak"));
                    fs::rename(&target, &dest).map_err(|e| failure(&target, e))?;
                    Some(dest)
                } else {
                    None
                };
                journal.push(Change {
                    target: target.clone(),
                    backup,
                    created: false,
                });
                if let Some(bytes) = edit.after() {
                    let mut file =
                        fs::File::create_new(&target).map_err(|e| failure(&target, e))?;
                    journal[n].created = true;
                    file.write_all(bytes)
                        .and_then(|()| file.sync_all())
                        .map_err(|e| failure(&target, e))?;
                }
            }
            cancel.check()?;
            let accepted = check()?;
            cancel.check()?;
            Ok(accepted)
        })();
        if !matches!(result, Ok(true)) {
            let mut failures = Vec::new();
            for change in journal.iter().rev() {
                if change.created {
                    if let Err(e) = fs::remove_file(&change.target) {
                        failures.push(failure(&change.target, e).to_string());
                        continue;
                    }
                }
                if let Some(backup) = &change.backup {
                    if change.target.exists() {
                        failures.push(format!("target occupied {}", change.target.display()));
                    } else if let Err(e) = fs::rename(backup, &change.target) {
                        failures.push(failure(backup, e).to_string());
                    }
                }
            }
            for path in directories.iter().rev() {
                if let Err(e) = fs::remove_dir(path) {
                    failures.push(failure(path, e).to_string())
                }
            }
            if let Err(e) = fs::remove_dir(&backup_dir) {
                failures.push(failure(&backup_dir, e).to_string())
            }
            if failures.is_empty() {
                return result.map(|_| Vec::new());
            }
            let error = result
                .err()
                .map(|e| e.to_string())
                .unwrap_or_else(|| "validation rejected patch".into());
            return Err(EngineError::Analysis(format!(
                "{error}. Rollback incomplete at {}: {}",
                backup_dir.display(),
                failures.join(", ")
            )));
        }
        let cleanup = || -> io::Result<()> {
            for saved in journal.into_iter().filter_map(|j| j.backup) {
                fs::remove_file(saved)?;
            }
            fs::remove_dir(&backup_dir)
        };
        cleanup().map_err(|e| {
            EngineError::Analysis(format!(
                "patch committed, backup cleanup failed at {}: {e}",
                backup_dir.display()
            ))
        })?;
        Ok(ordered.into_iter().map(|(path, _)| path).collect())
    }
}
