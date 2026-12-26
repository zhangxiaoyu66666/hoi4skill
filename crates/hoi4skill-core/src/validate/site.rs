//! Positions always refer to the original UTF-8 document, including CRLF and BOM bytes.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct SourceLine<'a> {
    pub number: usize,
    pub text: &'a str,
    pub start: usize,
}

pub(super) fn source_lines(text: &str) -> impl Iterator<Item = SourceLine<'_>> {
    text.lines().enumerate().map(move |(i, line)| {
        let line = if i == 0 {
            line.trim_start_matches('\u{feff}')
        } else {
            line
        };
        SourceLine {
            number: i + 1,
            text: line,
            start: line.as_ptr() as usize - text.as_ptr() as usize,
        }
    })
}

impl SourceLine<'_> {
    pub fn span(&self, token: &str) -> SourceSpan {
        let offset = token.as_ptr() as usize - self.text.as_ptr() as usize;
        debug_assert_eq!(self.text.get(offset..offset + token.len()), Some(token));
        SourceSpan {
            line: self.number,
            column: self.text[..offset].chars().count() + 1,
            byte_start: self.start + offset,
            byte_end: self.start + offset + token.len(),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Site<'a> {
    pub path: Option<&'a Path>,
    pub symbol: Option<&'a str>,
    pub span: Option<SourceSpan>,
    pub class: Option<&'a str>,
    pub evidence: Option<&'a str>,
    pub detail: Option<(&'a str, &'a str)>,
}

impl<'a> Site<'a> {
    pub fn file(path: &'a Path) -> Self {
        Self {
            path: Some(path),
            ..Self::default()
        }
    }

    pub fn symbol(path: &'a Path, symbol: &'a str) -> Self {
        Self {
            symbol: Some(symbol),
            ..Self::file(path)
        }
    }

    pub fn explain(mut self, code: &'a str, zh: &'a str) -> Self {
        self.detail = Some((code, zh));
        self
    }

    pub fn at(mut self, span: SourceSpan) -> Self {
        self.span = Some(span);
        self
    }
}
