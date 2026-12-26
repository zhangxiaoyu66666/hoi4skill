//! Incremental local knowledge-base and template summaries.
//!
//! P1 is read-only for final mod content: these commands scan existing
//! game/mod files, record changed evidence, and summarize reusable templates
//! for later safety gates.

use crate::*;

pub struct KnowledgeRoot {
    pub kind: String,
    pub root: PathBuf,
}

#[derive(Clone, serde::Serialize)]
pub struct KnowledgeFile {
    pub cache_key: String,
    pub root_kind: String,
    pub path: String,
    pub extension: String,
    pub bytes: u64,
    pub modified_unix: u64,
    pub hash: String,
    pub change: String,
}

#[cfg(feature = "cli-workflows")]
pub struct TemplateSummary {
    pub id: String,
    pub lane: String,
    pub count: usize,
    pub evidence_files: Vec<String>,
    pub reuse_rule: String,
}

#[cfg(feature = "cli-workflows")]
pub fn knowledge_source_kind(source: &str) -> EngineResult<&'static str> {
    match source {
        "target" | "target_mod" | "mod" => Ok("target_mod"),
        "parent" | "dependency" | "dependency_mod" | "mod-path" => Ok("dependency_mod"),
        "game" | "game_root" => Ok("game"),
        _ => Err(EngineError::Analysis(format!(
            "unknown --source {source}; expected target, parent, dependency, or game"
        ))),
    }
}

#[cfg(feature = "cli-workflows")]
pub fn knowledge_manifest_files(paths: &[PathBuf]) -> EngineResult<Vec<KnowledgeFile>> {
    let mut files = Vec::new();
    for path in paths {
        if !path.is_file() {
            return Err(EngineError::Analysis(format!(
                "{}: manifest is not a file",
                path.display()
            )));
        }
        let root = KnowledgeRoot {
            kind: "manifest".to_string(),
            root: path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from(".")),
        };
        files.push(knowledge_file_from_path(&root, path, &BTreeMap::new())?);
    }
    Ok(files)
}

/// A content-based refresh over the effective winners, with project files first
/// when max_files limits the snapshot. Virtual files have no mtime (zero).
pub fn knowledge_base_refresh_overlay(
    source: &dyn SourceOverlay,
    previous: &BTreeMap<String, String>,
    max_files: usize,
    cancel: &dyn CancelProbe,
) -> EngineResult<Vec<KnowledgeFile>> {
    let view = SourceView::new(Path::new("."), source, cancel)?;
    let mut selected = Vec::new();
    for layer in [
        SourceLayer::ProjectMod,
        SourceLayer::ParentMod,
        SourceLayer::Dlc,
        SourceLayer::Game,
    ] {
        let kind = match layer {
            SourceLayer::ProjectMod => "target_mod",
            SourceLayer::ParentMod => "dependency_mod",
            SourceLayer::Dlc => "dlc",
            SourceLayer::Game => "game",
        };
        for entry in &view.files {
            cancel.check()?;
            if selected.len() >= max_files {
                break;
            }
            if entry.layer != layer
                || !is_knowledge_file(&entry.path)
                || entry
                    .path
                    .iter()
                    .any(|p| matches!(p.to_str(), Some(".git" | "target" | "node_modules")))
            {
                continue;
            }
            selected.push((entry, kind));
        }
    }
    let mut files = Vec::with_capacity(selected.len());
    ordered_slices(
        &selected,
        cancel,
        |(entry, _)| entry.bytes,
        |chunk| {
            let mut files = Vec::new();
            for &(entry, kind) in chunk {
                let bytes = view.bytes(&view.root.join(&entry.path))?;
                files.push(knowledge_file_from_bytes(
                    kind,
                    slash_path(&entry.path),
                    &bytes,
                    0,
                    previous,
                    cancel,
                )?);
            }
            Ok(files)
        },
        |part| {
            files.extend(part);
            cancel.check()
        },
    )?;
    files.sort_by(|a, b| a.cache_key.cmp(&b.cache_key));
    cancel.check()?;
    Ok(files)
}

#[cfg(feature = "cli-workflows")]
pub fn collect_knowledge_files(
    roots: &[KnowledgeRoot],
    previous: &BTreeMap<String, String>,
    max_files: usize,
) -> EngineResult<Vec<KnowledgeFile>> {
    let mut files = Vec::new();
    for root in roots {
        collect_knowledge_files_inner(root, &root.root, previous, max_files, &mut files)?;
        if files.len() >= max_files {
            break;
        }
    }
    files.sort_by(|a, b| a.cache_key.cmp(&b.cache_key));
    Ok(files)
}

#[cfg(feature = "cli-workflows")]
fn collect_knowledge_files_inner(
    root: &KnowledgeRoot,
    dir: &Path,
    previous: &BTreeMap<String, String>,
    max_files: usize,
    files: &mut Vec<KnowledgeFile>,
) -> EngineResult<()> {
    if files.len() >= max_files {
        return Ok(());
    }
    let mut entries = fs::read_dir(dir)
        .map_err(|e| format!("read dir {}: {e}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("read dir {}: {e}", dir.display()))?;
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        if files.len() >= max_files {
            break;
        }
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(OsStr::to_str).unwrap_or("");
            if matches!(name, ".git" | "target" | "node_modules") {
                continue;
            }
            collect_knowledge_files_inner(root, &path, previous, max_files, files)?;
        } else if path.is_file() && is_knowledge_file(&path) {
            files.push(knowledge_file_from_path(root, &path, previous)?);
        }
    }
    Ok(())
}

#[cfg(feature = "cli-workflows")]
fn knowledge_file_from_path(
    root: &KnowledgeRoot,
    path: &Path,
    previous: &BTreeMap<String, String>,
) -> EngineResult<KnowledgeFile> {
    let metadata = fs::metadata(path).map_err(|e| format!("metadata {}: {e}", path.display()))?;
    let bytes = crate::io_util::read_bytes(path)?;
    let rel = relative_slash_path(&root.root, path);
    let modified_unix = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    knowledge_file_from_bytes(
        &root.kind,
        rel,
        &bytes,
        modified_unix,
        previous,
        &NeverCancel,
    )
}

fn knowledge_file_from_bytes(
    kind: &str,
    rel: String,
    bytes: &[u8],
    modified_unix: u64,
    previous: &BTreeMap<String, String>,
    cancel: &dyn CancelProbe,
) -> EngineResult<KnowledgeFile> {
    let cache_key = format!("{kind}:{rel}");
    let hash = fnv1a_hex(bytes, cancel)?;
    let change = match previous.get(&cache_key) {
        Some(old) if old == &hash => "unchanged",
        Some(_) => "changed",
        None => "new",
    }
    .to_string();
    Ok(KnowledgeFile {
        cache_key,
        root_kind: kind.to_owned(),
        extension: Path::new(&rel)
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase(),
        path: rel,
        bytes: bytes.len() as u64,
        modified_unix,
        hash,
        change,
    })
}

fn is_knowledge_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "txt" | "yml" | "yaml" | "gfx" | "gui" | "asset" | "mod" | "md" | "json" | "csv"
    )
}

fn fnv1a_hex(bytes: &[u8], cancel: &dyn CancelProbe) -> EngineResult<String> {
    let mut hash = 0xcbf29ce484222325u64;
    for chunk in bytes.chunks(65536) {
        cancel.check()?;
        for byte in chunk {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    Ok(format!("{hash:016x}"))
}

#[cfg(feature = "cli-workflows")]
pub fn read_previous_knowledge_signatures(path: &Path) -> EngineResult<BTreeMap<String, String>> {
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    Ok(parse_previous_knowledge_signatures(&try_read_utf8_lossy(
        path,
    )?))
}

#[derive(serde::Deserialize)]
struct KnowledgeSignature {
    cache_key: Option<String>,
    hash: Option<String>,
    #[cfg(feature = "cli-workflows")]
    change: Option<String>,
}

#[derive(serde::Deserialize, Default)]
struct Refresh {
    #[serde(default)]
    files: Vec<KnowledgeSignature>,
    #[serde(default)]
    manifests: Vec<KnowledgeSignature>,
}

fn signatures(text: &str) -> impl Iterator<Item = KnowledgeSignature> {
    let refresh: Refresh =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or_default();
    refresh.files.into_iter().chain(refresh.manifests)
}

pub fn parse_previous_knowledge_signatures(text: &str) -> BTreeMap<String, String> {
    signatures(text)
        .filter_map(|row| Some((row.cache_key?, row.hash?)))
        .collect()
}

#[cfg(feature = "cli-workflows")]
pub fn read_changed_knowledge_cache_keys(path: &Path) -> EngineResult<BTreeSet<String>> {
    if !path.exists() {
        return Err(EngineError::Analysis(format!(
            "{}: knowledge refresh report not found",
            path.display()
        )));
    }
    let text = try_read_utf8_lossy(path)?;
    Ok(signatures(&text)
        .filter(|row| matches!(row.change.as_deref(), Some("new" | "changed" | "deleted")))
        .filter_map(|row| row.cache_key)
        .collect())
}

mod report;
pub use report::*;

#[cfg(feature = "cli-workflows")]
pub fn summarize_templates_from_roots(
    roots: &[KnowledgeRoot],
    files: &[KnowledgeFile],
    max_examples: usize,
) -> EngineResult<Vec<TemplateSummary>> {
    let mut summaries = template_summary_seed();
    for root in roots {
        for file in files.iter().filter(|file| file.root_kind == root.kind) {
            let path = root.root.join(file.path.replace('/', "\\"));
            let Ok(text) = try_read_utf8_lossy(&path) else {
                continue;
            };
            let lower_path = file.path.to_ascii_lowercase();
            let lower_text = text.to_ascii_lowercase();
            for summary in &mut summaries {
                if template_matches(&summary.id, &lower_path, &lower_text) {
                    summary.count += 1;
                    if summary.evidence_files.len() < max_examples
                        && !summary
                            .evidence_files
                            .iter()
                            .any(|existing| existing == &file.cache_key)
                    {
                        summary.evidence_files.push(file.cache_key.clone());
                    }
                }
            }
        }
    }
    Ok(summaries)
}

#[cfg(feature = "cli-workflows")]
fn template_summary_seed() -> Vec<TemplateSummary> {
    vec![
        template_summary("national_focus", "focus_tree", "reuse focus_tree/focus layout shape only; register new IDs and localisation before writing"),
        template_summary("event_chain", "events", "reuse country_event/news_event structure, trigger style, and option cadence only"),
        template_summary("decision", "decisions", "reuse decision category/decision shape only; verify visible/available/remove_effect scopes"),
        template_summary("national_spirit", "ideas", "reuse idea picture/modifier container shape only; modifiers must pass scope catalog later"),
        template_summary("dynamic_modifier", "dynamic_modifiers", "reuse scripted dynamic-modifier helper pattern; do not treat dynamic modifiers as national spirits"),
        template_summary("scripted_effect", "scripted_effects", "reuse effect wrapper names and variable plumbing only after symbol registration"),
        template_summary("scripted_trigger", "scripted_triggers", "reuse trigger wrappers only in trigger/limit/available contexts"),
        template_summary("gui", "gui", "reuse GUI mount/control/style evidence only; final GUI writes need later GUI gates"),
        template_summary("localisation_prose", "localisation", "learn punctuation, color-token, icon-token, and sentence cadence without copying prose"),
    ]
}

#[cfg(feature = "cli-workflows")]
fn template_summary(id: &str, lane: &str, reuse_rule: &str) -> TemplateSummary {
    TemplateSummary {
        id: id.to_string(),
        lane: lane.to_string(),
        count: 0,
        evidence_files: Vec::new(),
        reuse_rule: reuse_rule.to_string(),
    }
}

#[cfg(feature = "cli-workflows")]
fn template_matches(id: &str, lower_path: &str, lower_text: &str) -> bool {
    match id {
        "national_focus" => {
            lower_path.contains("common/national_focus") && lower_text.contains("focus")
        }
        "event_chain" => lower_path.contains("events") && lower_text.contains("_event"),
        "decision" => lower_path.contains("common/decisions") && lower_text.contains("decision"),
        "national_spirit" => lower_path.contains("common/ideas") && lower_text.contains("ideas"),
        "dynamic_modifier" => {
            lower_path.contains("common/dynamic_modifiers")
                || lower_text.contains("dynamic_modifier")
        }
        "scripted_effect" => lower_path.contains("common/scripted_effects"),
        "scripted_trigger" => lower_path.contains("common/scripted_triggers"),
        "gui" => lower_path.contains("common/scripted_guis") || lower_path.contains("interface/"),
        "localisation_prose" => {
            lower_path.contains("localisation") && lower_text.contains("_desc:")
        }
        _ => false,
    }
}
