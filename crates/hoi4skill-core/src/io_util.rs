//! Shared filesystem and path helpers used by the CLI commands.
//!
//! This module is deliberately small: command code decides what to read or
//! write, while these helpers keep path normalization and recursive traversal
//! behavior consistent.

use crate::{EngineError, EngineResult};
#[cfg(feature = "cli-workflows")]
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(feature = "cli-workflows")]
pub fn write_if_missing(path: &Path, bytes: &[u8]) -> EngineResult<bool> {
    if path.exists() {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    write_bytes(path, bytes)?;
    Ok(true)
}

pub fn relative_slash_path(root: &Path, path: &Path) -> String {
    slash_path(path.strip_prefix(root).unwrap_or(path))
}

#[cfg(feature = "cli-workflows")]
pub fn normalize_path(path: &str) -> EngineResult<PathBuf> {
    let p = PathBuf::from(path);
    let p = if p.is_absolute() {
        p
    } else {
        env::current_dir().map_err(|e| e.to_string())?.join(p)
    };
    Ok(p)
}

pub fn collect_files(root: &Path) -> EngineResult<Vec<PathBuf>> {
    let mut out = Vec::new();
    collect_files_inner(root, &mut out)?;
    Ok(out)
}

fn collect_files_inner(root: &Path, out: &mut Vec<PathBuf>) -> EngineResult<()> {
    for entry in fs::read_dir(root).map_err(|e| format!("read dir {}: {e}", root.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            collect_files_inner(&path, out)?;
        } else if metadata.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

pub fn read_utf8_lossy(path: &Path) -> Result<String, String> {
    try_read_utf8_lossy(path).map_err(String::from)
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn write_bytes(path: &Path, bytes: impl AsRef<[u8]>) -> EngineResult<()> {
    fs::write(path, bytes)
        .map_err(|error| EngineError::Analysis(format!("write {}: {error}", path.display())))
}

pub(crate) fn read_bytes(path: &Path) -> EngineResult<Vec<u8>> {
    fs::read(path).map_err(|e| EngineError::Read {
        path: path.to_owned(),
        message: e.to_string(),
    })
}

pub fn try_read_utf8_lossy(path: &Path) -> EngineResult<String> {
    let bytes = read_bytes(path)?;
    let mut text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => String::from_utf8_lossy(error.as_bytes()).into_owned(),
    };
    while text.starts_with('\u{feff}') {
        text.drain(..'\u{feff}'.len_utf8());
    }
    Ok(text)
}

pub fn extract_docx_document_text(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    let mut table_depth = 0usize;
    let mut in_table_cell = false;
    while let Some(start) = rest.find('<') {
        let text_before_tag = &rest[..start];
        if !text_before_tag.trim().is_empty() {
            out.push_str(&decode_xml_text(text_before_tag));
        }
        rest = &rest[start..];
        let Some(tag_end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..=tag_end];
        rest = &rest[tag_end + 1..];
        if tag.starts_with("<w:tab") {
            out.push('\t');
        } else if tag.starts_with("<w:br") {
            out.push('\n');
        } else if tag.starts_with("<w:tbl") {
            table_depth += 1;
        } else if tag.starts_with("</w:tbl") {
            table_depth = table_depth.saturating_sub(1);
            push_docx_row_separator(&mut out);
        } else if tag.starts_with("<w:tc") {
            in_table_cell = table_depth > 0;
        } else if tag.starts_with("</w:tc") {
            in_table_cell = false;
            push_docx_cell_separator(&mut out);
        } else if tag.starts_with("</w:tr") {
            push_docx_row_separator(&mut out);
        } else if tag.starts_with("</w:p") {
            if in_table_cell {
                push_docx_cell_paragraph_separator(&mut out);
            } else {
                out.push('\n');
            }
        } else if is_docx_text_tag(tag) {
            let Some(text_end) = rest.find("</w:t>") else {
                break;
            };
            out.push_str(&decode_xml_text(&rest[..text_end]));
            rest = &rest[text_end + "</w:t>".len()..];
        }
    }
    out.lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn is_docx_text_tag(tag: &str) -> bool {
    tag.starts_with("<w:t>") || tag.starts_with("<w:t ")
}

fn push_docx_cell_paragraph_separator(out: &mut String) {
    if !out.ends_with(['\n', '\t', ' ']) {
        out.push(' ');
    }
}

fn push_docx_cell_separator(out: &mut String) {
    trim_docx_cell_tail(out);
    out.push('\t');
}

fn push_docx_row_separator(out: &mut String) {
    trim_docx_row_tail(out);
    if !out.ends_with('\n') {
        out.push('\n');
    }
}

fn trim_docx_cell_tail(out: &mut String) {
    while out.ends_with([' ', '\n']) {
        out.pop();
    }
}

fn trim_docx_row_tail(out: &mut String) {
    while out.ends_with([' ', '\t', '\n']) {
        out.pop();
    }
}

pub fn decode_xml_text(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

pub fn slash_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
