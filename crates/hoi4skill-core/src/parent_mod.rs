//! P14 parent-mod override, conflict, and stale-template planning.

use crate::*;

pub fn indexed_text_files(root: &Path) -> Result<Vec<String>, String> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut files = collect_files(root)?
        .into_iter()
        .filter(|file| {
            matches!(
                file.extension().and_then(OsStr::to_str).unwrap_or(""),
                "txt" | "yml" | "gui" | "gfx" | "mod"
            )
        })
        .map(|file| relative_slash_path(root, &file))
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}

pub fn root_fingerprint(root: &Path) -> Result<String, String> {
    let mut hash: u64 = 0xcbf29ce484222325;
    for rel in indexed_text_files(root)?.into_iter().take(5000) {
        for byte in rel.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        let file_hash = file_hash_hex(&root.join(rel.replace('/', "\\")))?;
        for byte in file_hash.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    Ok(format!("{hash:016x}"))
}

pub fn file_hash_hex(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Ok(format!("{hash:016x}"))
}
