//! Clausewitz-style block and assignment parsing shared across HOI4 features.

use crate::*;

pub fn direct_blocks_named(text: &str, name: &str) -> Vec<String> {
    direct_child_blocks(text)
        .into_iter()
        .filter_map(|(key, block)| (key == name).then_some(block))
        .collect()
}

pub fn direct_block_ranges(text: &str) -> Vec<(String, NamedBlockRange)> {
    direct_block_slices(text)
        .into_iter()
        .map(|(key, content, close)| {
            (
                key.to_owned(),
                NamedBlockRange {
                    content: content.to_owned(),
                    close,
                    end: close + 1,
                },
            )
        })
        .collect()
}

pub(crate) fn direct_block_slices(text: &str) -> Vec<(&str, &str, usize)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut in_quote = false;
    let mut escape = false;
    let mut in_comment = false;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_comment {
            if ch == '\n' || ch == '\r' {
                in_comment = false;
            }
            i += 1;
            continue;
        }
        if in_quote {
            if ch == '"' && !escape {
                in_quote = false;
            }
            escape = ch == '\\' && !escape;
            i += 1;
            continue;
        }
        if ch == '#' {
            in_comment = true;
            i += 1;
            continue;
        }
        if ch == '"' {
            in_quote = true;
            escape = false;
            i += 1;
            continue;
        }
        if ch == '{' {
            depth += 1;
            i += 1;
            continue;
        }
        if ch == '}' {
            depth = (depth - 1).max(0);
            i += 1;
            continue;
        }
        if depth == 0 && is_identifier_byte(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_identifier_byte(bytes[i]) {
                i += 1;
            }
            let key = &text[start..i];
            let j = skip_ws_and_comments(text, i);
            let j = if j < bytes.len() && bytes[j] == b'=' {
                skip_ws_and_comments(text, j + 1)
            } else {
                j
            };
            if j < bytes.len() && bytes[j] == b'{' {
                if let Some((content, close)) = braced_slice_at(text, j) {
                    out.push((key, content, close));
                    i = close + 1;
                    continue;
                }
                break;
            }
            continue;
        }
        i += 1;
    }
    out
}

pub fn direct_child_blocks(text: &str) -> Vec<(String, String)> {
    direct_block_ranges(text)
        .into_iter()
        .map(|(key, range)| (key, range.content))
        .collect()
}

pub(crate) fn skip_ws_and_comments(text: &str, mut idx: usize) -> usize {
    let bytes = text.as_bytes();
    while idx < bytes.len() {
        if bytes[idx].is_ascii_whitespace() {
            idx += 1;
        } else if bytes[idx] == b'#' {
            while idx < bytes.len() && bytes[idx] != b'\n' && bytes[idx] != b'\r' {
                idx += 1;
            }
        } else {
            break;
        }
    }
    idx
}

pub fn braced_content_at(text: &str, open_byte: usize) -> Option<(String, usize)> {
    braced_slice_at(text, open_byte).map(|(block, end)| (block.to_owned(), end))
}
pub(crate) fn braced_slice_at(text: &str, open_byte: usize) -> Option<(&str, usize)> {
    if text.as_bytes().get(open_byte) != Some(&b'{') {
        return None;
    }
    let content_start = open_byte + 1;
    let mut depth = 1i32;
    let mut in_quote = false;
    let mut escape = false;
    let mut in_comment = false;
    for (offset, ch) in text[content_start..].char_indices() {
        if in_comment {
            if ch == '\n' || ch == '\r' {
                in_comment = false;
            }
            continue;
        }
        if in_quote {
            if ch == '"' && !escape {
                in_quote = false;
            }
            escape = ch == '\\' && !escape;
            continue;
        }
        if ch == '#' {
            in_comment = true;
            continue;
        }
        if ch == '"' {
            in_quote = true;
            escape = false;
            continue;
        }
        if ch == '{' {
            depth += 1;
        } else if ch == '}' {
            depth -= 1;
            if depth == 0 {
                let end = content_start + offset;
                return Some((&text[content_start..end], end));
            }
        }
    }
    None
}

pub fn quoted_value_end(text: &str, open_byte: usize) -> Option<usize> {
    if text.as_bytes().get(open_byte) != Some(&b'"') {
        return None;
    }
    let mut escape = false;
    for (offset, ch) in text[open_byte + 1..].char_indices() {
        if ch == '"' && !escape {
            return Some(open_byte + 1 + offset + 1);
        }
        if escape {
            escape = false;
        } else {
            escape = ch == '\\';
        }
    }
    None
}

pub fn blocks_named(text: &str, name: &str) -> Vec<String> {
    blocks_named_slices(text, name)
        .into_iter()
        .map(|(body, _)| body.to_owned())
        .collect()
}

pub(crate) fn blocks_named_slices<'a>(text: &'a str, name: &str) -> Vec<(&'a str, usize)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut in_quote = false;
    let mut escape = false;
    let mut in_comment = false;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_comment {
            if ch == '\n' || ch == '\r' {
                in_comment = false;
            }
            i += 1;
            continue;
        }
        if in_quote {
            if ch == '"' && !escape {
                in_quote = false;
            }
            escape = ch == '\\' && !escape;
            i += 1;
            continue;
        }
        if ch == '#' {
            in_comment = true;
            i += 1;
            continue;
        }
        if ch == '"' {
            in_quote = true;
            escape = false;
            i += 1;
            continue;
        }
        if !is_identifier_byte(bytes[i]) {
            i += 1;
            continue;
        }

        let start = i;
        while i < bytes.len() && is_identifier_byte(bytes[i]) {
            i += 1;
        }
        if &text[start..i] != name {
            continue;
        }
        let open = skip_ws_and_comments(text, i);
        let open = if open < bytes.len() && bytes[open] == b'=' {
            skip_ws_and_comments(text, open + 1)
        } else {
            open
        };
        if open < bytes.len() && bytes[open] == b'{' {
            if let Some((content, close)) = braced_slice_at(text, open) {
                out.push((content, close));
                i = close + 1;
            }
        }
    }
    out
}

pub fn direct_block_keys(block: &str) -> Vec<String> {
    let bytes = block.as_bytes();
    let mut keys = Vec::new();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut in_quote = false;
    let mut escape = false;
    let mut in_comment = false;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_comment {
            if ch == '\n' || ch == '\r' {
                in_comment = false;
            }
            i += 1;
            continue;
        }
        if ch == '"' && !escape {
            in_quote = !in_quote;
            i += 1;
            continue;
        }
        if in_quote {
            escape = ch == '\\' && !escape;
            i += 1;
            continue;
        }
        escape = false;
        if ch == '#' {
            in_comment = true;
            i += 1;
            continue;
        }
        if ch == '{' {
            depth += 1;
            i += 1;
            continue;
        }
        if ch == '}' {
            depth = (depth - 1).max(0);
            i += 1;
            continue;
        }
        if depth == 0 && is_identifier_byte(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_identifier_byte(bytes[i]) {
                i += 1;
            }
            let key = &block[start..i];
            let j = skip_ws_and_comments(block, i);
            if j < bytes.len() && (bytes[j] == b'=' || bytes[j] == b'{') {
                keys.push(key.to_string());
            }
            continue;
        }
        i += 1;
    }
    keys
}

pub fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b':' | b'^' | b'@')
}

pub fn block_assignment(block: &str, key: &str) -> Option<String> {
    find_assignment_in_text(block, key).map(str::to_string)
}

pub fn find_assignment_in_text<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut in_quote = false;
    let mut escape = false;
    let mut in_comment = false;
    let mut nested_fallback: Option<&'a str> = None;
    while i < bytes.len() {
        let ch = bytes[i];
        if in_comment {
            if ch == b'\n' || ch == b'\r' {
                in_comment = false;
            }
            i += 1;
            continue;
        }
        if in_quote {
            if ch == b'"' && !escape {
                in_quote = false;
            }
            escape = ch == b'\\' && !escape;
            i += 1;
            continue;
        }
        if ch == b'#' {
            in_comment = true;
            i += 1;
            continue;
        }
        if ch == b'"' {
            in_quote = true;
            escape = false;
            i += 1;
            continue;
        }
        if ch == b'{' {
            depth += 1;
            i += 1;
            continue;
        }
        if ch == b'}' {
            depth = (depth - 1).max(0);
            i += 1;
            continue;
        }
        if is_identifier_byte(ch) {
            let start = i;
            while i < bytes.len() && is_identifier_byte(bytes[i]) {
                i += 1;
            }
            let ident = &text[start..i];
            if ident == key {
                let mut j = i;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'=' && bytes.get(j + 1) != Some(&b'=') {
                    let mut v = j + 1;
                    while v < bytes.len() && bytes[v].is_ascii_whitespace() {
                        v += 1;
                    }
                    let val = read_assignment_value(&text[v..]);
                    if depth == 0 {
                        return Some(val);
                    }
                    if nested_fallback.is_none() {
                        nested_fallback = Some(val);
                    }
                }
            }
            continue;
        }
        i += 1;
    }
    nested_fallback
}

pub fn read_assignment_value(value: &str) -> &str {
    let value = value.trim_start();
    if let Some(quoted) = value.strip_prefix('"') {
        let bytes = quoted.as_bytes();
        let mut i = 0usize;
        let mut escape = false;
        while i < bytes.len() {
            let b = bytes[i];
            if b == b'"' && !escape {
                return &quoted[..i];
            }
            escape = b == b'\\' && !escape;
            i += 1;
        }
        return quoted;
    }
    let end = value
        .find(|c: char| c.is_whitespace() || matches!(c, '#' | '{' | '}'))
        .unwrap_or(value.len());
    value[..end].trim_matches('"')
}

pub fn resolve_texture(root: &Path, texturefile: &str) -> Option<PathBuf> {
    let mut direct = root.to_path_buf();
    let mut segments = Vec::new();
    for segment in texturefile
        .trim()
        .trim_matches('"')
        .split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".")
    {
        if segment == ".." {
            continue;
        }
        direct.push(segment);
        segments.push(segment);
    }
    if segments.is_empty() {
        return None;
    }
    if direct.exists() {
        return Some(direct);
    }
    let mut current = root.to_path_buf();
    for segment in segments {
        let exact = current.join(segment);
        if exact.exists() {
            current = exact;
            continue;
        }
        let entries = fs::read_dir(&current).ok()?;
        let matched = entries.flatten().find_map(|entry| {
            let file_name = entry.file_name();
            file_name
                .to_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(segment))
                .then(|| entry.path())
        })?;
        current = matched;
    }
    current.exists().then_some(current)
}

#[cfg(feature = "cli-workflows")]
pub fn write_icon_preview(
    output: &Path,
    root: &Path,
    rows: &[(Sprite, String, String, String)],
) -> EngineResult<()> {
    let mut tsv = String::from("name\ttexturefile\tlocal_path\tstatus\n");
    let mut cards = String::new();
    for (sprite, local, preview, status) in rows {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            sprite.name, sprite.texturefile, local, status
        ));
        let image = if preview.is_empty() {
            "<div class=\"no-preview\">No Preview</div>".to_string()
        } else {
            format!(
                "<img src=\"{}\" alt=\"{}\">",
                html_escape(preview),
                html_escape(&sprite.name)
            )
        };
        cards.push_str(&format!(
            "<article class=\"card\"><div class=\"thumb\">{}</div><h2>{}</h2><p><b>texture</b> {}</p><p><b>status</b> {}</p><p class=\"path\">{}</p></article>\n",
            image,
            html_escape(&sprite.name),
            html_escape(&sprite.texturefile),
            html_escape(status),
            html_escape(local)
        ));
    }
    let html = format!(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><title>HOI4 Icon Preview</title>
<style>body{{margin:0;font-family:Segoe UI,Arial,sans-serif;background:#f5f2ec;color:#242424}}header{{padding:18px 24px;background:#243447;color:white}}header h1{{margin:0 0 6px;font-size:22px}}header p{{margin:0;color:#d8e1ea;font-size:13px}}.toolbar{{padding:12px 24px;background:white;border-bottom:1px solid #ddd;position:sticky;top:0}}input{{width:min(560px,100%);padding:8px 10px;font-size:14px;border:1px solid #b8b8b8;border-radius:4px}}.grid{{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:12px;padding:16px 24px 28px}}.card{{background:white;border:1px solid #ddd;border-radius:6px;padding:10px;min-width:0}}.thumb{{height:128px;display:grid;place-items:center;background:#202833;border-radius:4px;overflow:hidden}}.thumb img{{max-width:112px;max-height:112px}}.no-preview{{color:#cfd6df;font-size:13px}}h2{{font-size:14px;margin:10px 0 6px;overflow-wrap:anywhere}}p{{margin:4px 0;font-size:12px;line-height:1.35;overflow-wrap:anywhere}}.path{{color:#666}}</style></head>
<body><header><h1>HOI4 Icon Preview</h1><p>Mod: {} | Items: {}</p></header><div class="toolbar"><input id="filter" placeholder="Filter by sprite name or texture path"></div><main class="grid" id="grid">{}</main><script>const input=document.getElementById('filter');const cards=[...document.querySelectorAll('.card')];input.addEventListener('input',()=>{{const q=input.value.toLowerCase();for(const card of cards){{card.style.display=card.innerText.toLowerCase().includes(q)?'':'none';}}}});</script></body></html>"#,
        html_escape(&root.display().to_string()),
        rows.len(),
        cards
    );
    fs::write(output.join("index.html"), html)
        .map_err(|e| format!("write icon preview html: {e}"))?;
    fs::write(output.join("icons.tsv"), tsv).map_err(|e| format!("write icons.tsv: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod slices {
    use super::*;
    #[test]
    fn nested_blocks_borrow_the_original_utf8_bytes() {
        let text = "outer = { # comment }
 inner = { key = \"汉字 }\" } }";
        let (name, body, close) = direct_block_slices(text)[0];
        assert_eq!(name, "outer");
        assert_eq!(close, text.len() - 1);
        let (inner, offset) = blocks_named_slices(body, "inner")[0];
        assert_eq!(inner, " key = \"汉字 }\" ");
        assert_eq!(inner.as_ptr(), text[text.find(" key").unwrap()..].as_ptr());
        assert_eq!(body.as_bytes()[offset], b'}');
    }
}
