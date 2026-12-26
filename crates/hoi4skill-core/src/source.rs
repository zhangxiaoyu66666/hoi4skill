//! Per-request, read-only access to the effective HOI4 file tree.
//! Virtual paths are relative to a mount, never to the process working directory.

use rayon::prelude::*;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

pub type EngineResult<T> = Result<T, EngineError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    Cancelled,
    InvalidPath(PathBuf),
    Read { path: PathBuf, message: String },
    Analysis(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => f.write_str("operation cancelled"),
            Self::InvalidPath(path) => write!(f, "invalid virtual path: {}", path.display()),
            Self::Read { path, message } => write!(f, "read {}: {message}", path.display()),
            Self::Analysis(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for EngineError {}

// String-returning hosts and legacy CLI handlers convert at the outer boundary.
// Inside the engine, passing EngineResult through preserves cancellation and paths.
impl From<EngineError> for String {
    fn from(error: EngineError) -> Self {
        error.to_string()
    }
}

impl From<String> for EngineError {
    fn from(message: String) -> Self {
        Self::Analysis(message)
    }
}

pub trait CancelProbe: Send + Sync {
    fn is_cancelled(&self) -> bool;
    fn check(&self) -> EngineResult<()> {
        if self.is_cancelled() {
            Err(EngineError::Cancelled)
        } else {
            Ok(())
        }
    }
}

impl CancelProbe for AtomicBool {
    fn is_cancelled(&self) -> bool {
        self.load(Ordering::Relaxed)
    }
}

#[derive(Debug, Default)]
pub struct NeverCancel;

impl CancelProbe for NeverCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
}

/// Order is the load priority. A project draft shadows every lower layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SourceLayer {
    Game,
    Dlc,
    ParentMod,
    ProjectMod,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub path: PathBuf,
    pub layer: SourceLayer,
    /// Scheduling hint. A host may set this to zero if the size is unknown.
    pub bytes: u64,
}

/// A snapshot must enumerate one winner per path and return those same bytes
/// until the operation finishes. Hosts can provide archive-backed readers too.
pub trait SourceOverlay: Send + Sync {
    fn files(&self, cancel: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>>;
    fn read(&self, path: &Path, cancel: &dyn CancelProbe) -> EngineResult<Arc<[u8]>>;

    /// Optional content version. Without one, hosts must list same-size edits in changed.
    fn file_revision(&self, _path: &Path) -> Option<u64> {
        None
    }

    /// Restrict enumeration for bounded queries, e.g. event graphs.
    fn files_in(&self, dirs: &[&str], cancel: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
        let mut files = self.files(cancel)?;
        if !dirs.is_empty() {
            let dirs = dirs
                .iter()
                .map(|d| virtual_path(Path::new(d)))
                .collect::<EngineResult<Vec<_>>>()?;
            let mut selected = Vec::new();
            for mut file in files {
                cancel.check()?;
                file.path = virtual_path(&file.path)?;
                if dirs.iter().any(|dir| file.path.starts_with(dir)) {
                    selected.push(file);
                }
            }
            files = selected;
        }
        Ok(files)
    }

    /// Hosts with seekable assets can avoid loading whole textures.
    fn read_prefix(
        &self,
        path: &Path,
        limit: usize,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Vec<u8>> {
        cancel.check()?;
        let bytes = self.read(path, cancel)?;
        cancel.check()?;
        Ok(bytes[..bytes.len().min(limit)].to_vec())
    }
}

pub(crate) fn virtual_path(path: &Path) -> EngineResult<PathBuf> {
    let invalid = || EngineError::InvalidPath(path.to_owned());
    let raw = path.to_str().ok_or_else(invalid)?.replace('\\', "/");
    if raw.is_empty() || raw.contains([':', '\0']) || raw.starts_with('/') {
        return Err(invalid());
    }
    let mut relative = PathBuf::new();
    for part in Path::new(&raw).components() {
        match part {
            Component::Normal(name) => relative.push(name),
            Component::CurDir => (),
            _ => return Err(invalid()),
        }
    }
    if relative.as_os_str().is_empty() {
        return Err(invalid());
    }
    Ok(relative)
}

pub(crate) fn path_key(path: &Path) -> String {
    crate::slash_path(path).to_ascii_lowercase()
}

/// Match slash-separated project paths consistently across hosts and Windows CLI input.
pub(crate) struct AuditFilter(Option<std::collections::BTreeSet<String>>);

impl AuditFilter {
    pub(crate) fn new(changed_only: bool, changed: &[String]) -> EngineResult<Self> {
        if !changed_only {
            return Ok(Self(None));
        }
        if changed.is_empty() {
            return Err(EngineError::Analysis(
                "--changed-only requires at least one --changed <path>".into(),
            ));
        }
        let paths = changed
            .iter()
            .map(|file| virtual_path(Path::new(file)).map(|path| path_key(&path)))
            .collect::<EngineResult<_>>()?;
        Ok(Self(Some(paths)))
    }

    pub(crate) fn changed_only(&self) -> bool {
        self.0.is_some()
    }

    pub(crate) fn matches(&self, file: &str) -> bool {
        self.0
            .as_ref()
            .is_none_or(|paths| paths.contains(&path_key(Path::new(file))))
    }
}

fn read_disk(path: &Path, cancel: &dyn CancelProbe) -> EngineResult<Arc<[u8]>> {
    read_disk_limited(path, u64::MAX, cancel)
}

pub(crate) fn read_disk_limited(
    path: &Path,
    limit: u64,
    cancel: &dyn CancelProbe,
) -> EngineResult<Arc<[u8]>> {
    let error = |e: std::io::Error| EngineError::Read {
        path: path.to_owned(),
        message: e.to_string(),
    };
    cancel.check()?;
    let mut file = fs::File::open(path).map_err(error)?.take(limit);
    let mut data = Vec::new();
    loop {
        cancel.check()?;
        let n = (&mut file)
            .take(256 * 1024)
            .read_to_end(&mut data)
            .map_err(error)?;
        if n < 256 * 1024 {
            break;
        }
    }
    cancel.check()?;
    Ok(data.into())
}

/// Single real directory, e.g. the CLI's project root.
#[derive(Clone, Debug)]
pub struct FsSourceOverlay {
    root: PathBuf,
    layer: SourceLayer,
}

impl FsSourceOverlay {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self::for_layer(root, SourceLayer::ProjectMod)
    }
    pub fn for_layer(root: impl Into<PathBuf>, layer: SourceLayer) -> Self {
        Self {
            root: root.into(),
            layer,
        }
    }
}

impl SourceOverlay for FsSourceOverlay {
    fn files(&self, cancel: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
        self.files_in(&[], cancel)
    }

    fn files_in(&self, dirs: &[&str], cancel: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
        cancel.check()?;
        let mut files = Vec::new();
        let mut pending = Vec::new();
        if dirs.is_empty() {
            pending.push(PathBuf::new());
        } else {
            for dir in dirs {
                let path = virtual_path(Path::new(dir))?;
                if self
                    .root
                    .join(&path)
                    .try_exists()
                    .map_err(|e| EngineError::Read {
                        path: self.root.join(&path),
                        message: e.to_string(),
                    })?
                    && !pending.iter().any(|p| path.starts_with(p))
                {
                    pending.retain(|p| !p.starts_with(&path));
                    pending.push(path);
                }
            }
        }
        // Expand one level on this thread, then give each subtree its own
        // iterative stack. Do not follow symlinks or spawn nested pools.
        let mut subtrees = Vec::new();
        pending.sort();
        for root in pending {
            self.read_level(&root, &mut subtrees, &mut files, cancel)?;
        }
        subtrees.sort();
        for batch in subtrees.chunks(rayon::current_num_threads().clamp(1, 16)) {
            cancel.check()?;
            let partials = batch
                .par_iter()
                .map(|root| {
                    let mut pending = vec![root.to_owned()];
                    let mut out = Vec::new();
                    while let Some(relative) = pending.pop() {
                        self.read_level(&relative, &mut pending, &mut out, cancel)?;
                    }
                    Ok::<_, EngineError>(out)
                })
                .collect::<Vec<_>>();
            for partial in partials {
                let part = partial?;
                cancel.check()?;
                files.extend(part);
            }
        }
        files.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        cancel.check()?;
        Ok(files)
    }

    fn read(&self, path: &Path, cancel: &dyn CancelProbe) -> EngineResult<Arc<[u8]>> {
        read_disk(&self.root.join(virtual_path(path)?), cancel)
    }
    fn read_prefix(
        &self,
        path: &Path,
        limit: usize,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Vec<u8>> {
        Ok(read_disk_limited(&self.root.join(virtual_path(path)?), limit as u64, cancel)?.to_vec())
    }
}
impl FsSourceOverlay {
    fn read_level(
        &self,
        relative: &Path,
        pending: &mut Vec<PathBuf>,
        files: &mut Vec<SourceFile>,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<()> {
        cancel.check()?;
        let dir = self.root.join(relative);
        let error = |e: std::io::Error| EngineError::Read {
            path: dir.clone(),
            message: e.to_string(),
        };
        for entry in fs::read_dir(&dir).map_err(error)? {
            cancel.check()?;
            let entry = entry.map_err(error)?;
            let path = relative.join(entry.file_name());
            let kind = entry.file_type().map_err(error)?;
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() {
                files.push(SourceFile {
                    path,
                    layer: self.layer,
                    bytes: entry.metadata().map_err(error)?.len(),
                });
            }
        }
        cancel.check()
    }
}

#[derive(Clone, Debug)]
enum Content {
    Disk(PathBuf),
    Bytes(Arc<[u8]>, u64),
}

/// An effective manifest, not a recursive mount. Physical paths can be unrelated
/// to the virtual path. Disk entries are opened only if still visible on read.
#[derive(Default, Clone, Debug)]
pub struct MemorySourceOverlay {
    entries: BTreeMap<String, (SourceFile, Content)>,
}

impl MemorySourceOverlay {
    pub fn new() -> Self {
        Self::default()
    }

    fn insert(
        &mut self,
        layer: SourceLayer,
        path: &Path,
        content: Content,
        bytes: u64,
    ) -> EngineResult<()> {
        let path = virtual_path(path)?;
        let key = path_key(&path);
        if let Some((old, body)) = self.entries.get(&key) {
            if old.layer > layer
                || (old.layer == layer
                    && matches!(body, Content::Bytes(..))
                    && matches!(content, Content::Disk(_)))
            {
                return Ok(());
            }
        }
        self.entries
            .insert(key, (SourceFile { path, layer, bytes }, content));
        Ok(())
    }

    pub fn insert_disk(
        &mut self,
        layer: SourceLayer,
        path: impl AsRef<Path>,
        physical: impl Into<PathBuf>,
    ) -> EngineResult<()> {
        self.insert(layer, path.as_ref(), Content::Disk(physical.into()), 0)
    }
    pub fn insert_bytes(
        &mut self,
        layer: SourceLayer,
        path: impl AsRef<Path>,
        bytes: impl Into<Arc<[u8]>>,
    ) -> EngineResult<()> {
        let data = bytes.into();
        let size = data.len() as u64;
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        data.hash(&mut hasher);
        self.insert(
            layer,
            path.as_ref(),
            Content::Bytes(data, hasher.finish()),
            size,
        )
    }
    pub fn insert_text(
        &mut self,
        layer: SourceLayer,
        path: impl AsRef<Path>,
        text: impl Into<String>,
    ) -> EngineResult<()> {
        self.insert_bytes(layer, path, text.into().into_bytes())
    }
    /// Remove the effective entry. Supply the newly visible lower file, if any.
    pub fn remove(&mut self, path: impl AsRef<Path>) -> EngineResult<()> {
        self.entries
            .remove(&path_key(&virtual_path(path.as_ref())?));
        Ok(())
    }
}

impl SourceOverlay for MemorySourceOverlay {
    fn file_revision(&self, path: &Path) -> Option<u64> {
        match &self.entries.get(&path_key(path))?.1 {
            Content::Bytes(_, version) => Some(*version),
            Content::Disk(_) => None,
        }
    }
    fn files(&self, cancel: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
        cancel.check()?;
        self.entries
            .values()
            .map(|(file, _)| {
                cancel.check()?;
                Ok(file.clone())
            })
            .collect()
    }
    fn read(&self, path: &Path, cancel: &dyn CancelProbe) -> EngineResult<Arc<[u8]>> {
        cancel.check()?;
        let key = path_key(&virtual_path(path)?);
        match self.entries.get(&key) {
            Some((_, Content::Bytes(data, _))) => Ok(Arc::clone(data)),
            Some((_, Content::Disk(physical))) => read_disk(physical, cancel),
            None => Err(EngineError::Read {
                path: path.to_owned(),
                message: "not in effective manifest".into(),
            }),
        }
    }

    fn read_prefix(
        &self,
        path: &Path,
        limit: usize,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Vec<u8>> {
        cancel.check()?;
        let key = path_key(&virtual_path(path)?);
        if let Some((_, Content::Disk(physical))) = self.entries.get(&key) {
            return Ok(read_disk_limited(physical, limit as u64, cancel)?.to_vec());
        }
        let data = self.read(path, cancel)?;
        Ok(data[..data.len().min(limit)].to_vec())
    }
}

/// Keep the logical diagnostic root separate from the source of bytes.
pub(crate) struct SourceView<'a> {
    pub root: &'a Path,
    pub source: &'a dyn SourceOverlay,
    pub cancel: &'a dyn CancelProbe,
    pub files: Vec<SourceFile>,
}

impl<'a> SourceView<'a> {
    pub fn new(
        root: &'a Path,
        source: &'a dyn SourceOverlay,
        cancel: &'a dyn CancelProbe,
    ) -> EngineResult<Self> {
        Self::in_dirs(root, source, &[], cancel)
    }

    pub fn in_dirs(
        root: &'a Path,
        source: &'a dyn SourceOverlay,
        dirs: &[&str],
        cancel: &'a dyn CancelProbe,
    ) -> EngineResult<Self> {
        cancel.check()?;
        let mut files = source.files_in(dirs, cancel)?;
        for file in &mut files {
            cancel.check()?;
            file.path = virtual_path(&file.path)?;
        }
        files.sort_unstable_by(|a, b| a.layer.cmp(&b.layer).then_with(|| a.path.cmp(&b.path)));
        cancel.check()?;
        Ok(Self {
            root,
            source,
            cancel,
            files,
        })
    }

    pub fn chunks<T: Send>(
        &self,
        map: impl Fn(&[SourceFile]) -> EngineResult<T> + Sync,
        consume: impl FnMut(T) -> EngineResult<()>,
    ) -> EngineResult<()> {
        crate::ordered_slices(&self.files, self.cancel, |f| f.bytes, map, consume)
    }

    pub fn bytes(&self, path: &Path) -> EngineResult<Arc<[u8]>> {
        self.cancel.check()?;
        let relative = path
            .strip_prefix(self.root)
            .map_err(|_| EngineError::InvalidPath(path.to_owned()))?;
        let result = self.source.read(relative, self.cancel)?;
        self.cancel.check()?;
        Ok(result)
    }

    pub fn text(&self, path: &Path) -> EngineResult<String> {
        Ok(decode_text(&self.bytes(path)?))
    }
}

pub(crate) fn decode_text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .trim_start_matches('\u{feff}')
        .to_owned()
}
