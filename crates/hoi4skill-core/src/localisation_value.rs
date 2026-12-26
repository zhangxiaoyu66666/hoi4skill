pub(crate) fn quoted_entry(line: &str) -> Option<(&str, QuotedValue<'_>)> {
    let trimmed = line.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    if trimmed.starts_with("l_") && trimmed.ends_with(':') {
        return None;
    }
    let colon = trimmed.find(':')?;
    let key = trimmed[..colon].trim();
    if key.is_empty() {
        return None;
    }
    let mut rest = trimmed[colon + 1..].trim_start();
    while rest.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        rest = &rest[1..];
    }
    rest = rest.trim_start();
    Some((key, quoted_value(rest)?))
}

pub fn parse_localisation_line(line: &str) -> Option<(String, String)> {
    let (key, value) = quoted_entry(line)?;
    Some((key.to_owned(), value.decoded.into_owned()))
}

#[cfg(feature = "cli-workflows")]
pub fn parse_quoted_value(value: &str) -> Option<String> {
    Some(quoted_value(value)?.decoded.into_owned())
}

/// Track only escapes. Plain quoted values borrow the input line directly.
pub(crate) struct QuotedValue<'a> {
    pub decoded: std::borrow::Cow<'a, str>,
    raw: &'a str,
    escapes: Vec<usize>,
}

impl<'a> QuotedValue<'a> {
    pub fn original(&self, range: std::ops::Range<usize>) -> &'a str {
        let offset = |i| i + self.escapes.partition_point(|&pos| pos < i);
        &self.raw[offset(range.start)..offset(range.end)]
    }
}

fn quoted_value(value: &str) -> Option<QuotedValue<'_>> {
    let quoted = value.strip_prefix('"')?;
    let mut out = String::new();
    let mut escapes = Vec::new();
    let mut begin = 0;
    let mut chars = quoted.char_indices();
    while let Some((i, ch)) = chars.next() {
        if ch == '"' {
            let raw = &quoted[..i];
            let decoded = if escapes.is_empty() {
                std::borrow::Cow::Borrowed(raw)
            } else {
                out.push_str(&quoted[begin..i]);
                std::borrow::Cow::Owned(out)
            };
            return Some(QuotedValue {
                raw,
                decoded,
                escapes,
            });
        }
        if ch == '\\' {
            out.push_str(&quoted[begin..i]);
            escapes.push(out.len());
            let (j, escaped) = chars.next()?;
            out.push(match escaped {
                'n' => '\n',
                't' => '\t',
                other => other,
            });
            begin = j + escaped.len_utf8();
        }
    }
    None
}
