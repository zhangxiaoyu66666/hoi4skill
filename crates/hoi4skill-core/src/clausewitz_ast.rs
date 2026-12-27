//! Jomini-backed Clausewitz AST parser and structured traversal helpers.
//!
//! Uses `jomini::TextTape` so comments (`# ...`), quoted strings, UTF-8 BOM,
//! and Clausewitz operators (`=`, `<`, `<=`, `>`, `>=`, `!=`, `?=`) are
//! handled consistently with Paradox's engine parser.

use crate::EngineResult;
use jomini::text::{Operator, TextToken};
use jomini::TextTape;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClausewitzOp {
    Eq,
    Exact,
    Exists,
    Lt,
    Le,
    Gt,
    Ge,
    NotEq,
}

impl ClausewitzOp {
    #[cfg(feature = "cli-workflows")]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::Exact => "==",
            Self::Exists => "?=",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::NotEq => "!=",
        }
    }

    fn from_jomini(op: Operator) -> Self {
        match op {
            Operator::Equal => Self::Eq,
            Operator::Exact => Self::Exact,
            Operator::Exists => Self::Exists,
            Operator::LessThan => Self::Lt,
            Operator::LessThanEqual => Self::Le,
            Operator::GreaterThan => Self::Gt,
            Operator::GreaterThanEqual => Self::Ge,
            Operator::NotEqual => Self::NotEq,
        }
    }
}

/// Byte offsets are zero-based, half-open and include a possible UTF-8 BOM.
/// Lines and Unicode scalar columns start at 1. The BOM has no display width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SourceSpan {
    pub line: usize,
    pub column: usize,
    pub byte_start: usize,
    pub byte_end: usize,
}

#[cfg(any(test, feature = "cli-workflows"))]
pub use owned::*;

#[cfg(any(test, feature = "cli-workflows"))]
mod owned {
    use super::*;
    struct Locations<'a> {
        text: &'a str,
        lines: Vec<usize>,
        extra: Vec<(usize, usize)>,
    }

    impl<'a> Locations<'a> {
        fn new(text: &'a str) -> Self {
            let bom = usize::from(text.starts_with('\u{feff}')) * 3;
            let mut lines = vec![bom];
            let mut extra = Vec::new();
            let mut count = 0;
            for (i, ch) in text.char_indices() {
                if ch == '\n' {
                    lines.push(i + 1)
                }
                if ch.len_utf8() > 1 {
                    count += ch.len_utf8() - 1;
                    extra.push((i, count));
                }
            }
            Self { text, lines, extra }
        }
        fn extra_before(&self, pos: usize) -> usize {
            let end = self.extra.partition_point(|&(offset, _)| offset < pos);
            self.extra[..end].last().map_or(0, |&(_, n)| n)
        }
        fn token(&self, token: &TextToken<'_>) -> Option<SourceSpan> {
            let scalar = token.as_scalar()?;
            let bytes = scalar.as_bytes();
            let start = (bytes.as_ptr() as usize).checked_sub(self.text.as_ptr() as usize)?;
            let end = start.checked_add(bytes.len())?;
            self.text.get(start..end)?;
            let line = self.lines.partition_point(|&p| p <= start);
            let base = *self.lines.get(line.checked_sub(1)?)?;
            Some(SourceSpan {
                line,
                column: 1 + start - base - (self.extra_before(start) - self.extra_before(base)),
                byte_start: start,
                byte_end: end,
            })
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct ClausewitzField {
        pub span: Option<SourceSpan>,
        pub value_span: Option<SourceSpan>,
        pub key: String,
        pub op: ClausewitzOp,
        pub value: ClausewitzVal,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum ClausewitzVal {
        Scalar(String),
        Quoted(String),
        Object(Vec<ClausewitzField>),
        Array(Vec<ClausewitzVal>),
        HeaderBlock(String, Box<ClausewitzVal>),
    }

    #[cfg(feature = "cli-workflows")]
    impl ClausewitzVal {
        pub fn as_str(&self) -> Option<&str> {
            match self {
                Self::Scalar(s) | Self::Quoted(s) => Some(s.as_str()),
                _ => None,
            }
        }

        pub fn as_object(&self) -> Option<&[ClausewitzField]> {
            match self {
                Self::Object(fields) => Some(fields.as_slice()),
                _ => None,
            }
        }

        #[cfg(feature = "cli-workflows")]
        pub fn as_array(&self) -> Option<&[ClausewitzVal]> {
            match self {
                Self::Array(items) => Some(items.as_slice()),
                _ => None,
            }
        }

        pub fn field(&self, key: &str) -> Option<&ClausewitzField> {
            self.as_object()?
                .iter()
                .find(|field| field.key.eq_ignore_ascii_case(key))
        }

        pub fn field_str(&self, key: &str) -> Option<&str> {
            self.field(key).and_then(|field| field.value.as_str())
        }

        #[cfg(feature = "cli-workflows")]
        pub fn field_i32(&self, key: &str) -> Option<i32> {
            self.field_str(key)?.trim().parse::<i32>().ok()
        }

        #[cfg(feature = "cli-workflows")]
        pub fn fields_named<'a>(&'a self, key: &'a str) -> Vec<&'a ClausewitzField> {
            let Some(fields) = self.as_object() else {
                return Vec::new();
            };
            fields
                .iter()
                .filter(|field| field.key.eq_ignore_ascii_case(key))
                .collect()
        }
    }

    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct ClausewitzAst {
        pub utf8_bom: bool,
        pub fields: Vec<ClausewitzField>,
        pub items: Vec<ClausewitzVal>,
    }

    impl ClausewitzAst {
        pub fn parse(text: &str) -> EngineResult<Self> {
            let tape = TextTape::from_slice(text.as_bytes())
                .map_err(|err| format!("Clausewitz parse error: {err}"))?;
            let tokens = tape.tokens();
            let mut depth = 0usize;
            for token in tokens {
                match token {
                    TextToken::Object { .. } | TextToken::Array { .. } => depth += 1,
                    TextToken::End(_) => depth = depth.saturating_sub(1),
                    _ => (),
                }
                if depth > 128 {
                    return Err(crate::EngineError::Analysis(
                        "Clausewitz nesting exceeds AST traversal limit".into(),
                    ));
                }
            }
            let (fields, items, _) =
                parse_object_range(&Locations::new(text), tokens, 0, tokens.len());
            Ok(Self {
                utf8_bom: tape.utf8_bom(),
                fields,
                items,
            })
        }

        #[cfg(feature = "cli-workflows")]
        pub fn top_level_blocks<'a>(&'a self, name: &'a str) -> Vec<&'a [ClausewitzField]> {
            self.fields
                .iter()
                .filter(|field| field.key.eq_ignore_ascii_case(name))
                .filter_map(|field| field.value.as_object())
                .collect()
        }

        #[cfg(feature = "cli-workflows")]
        pub fn field_str(&self, key: &str) -> Option<&str> {
            self.fields
                .iter()
                .find(|field| field.key.eq_ignore_ascii_case(key))
                .and_then(|field| field.value.as_str())
        }

        #[cfg(feature = "cli-workflows")]
        pub fn field_i32(&self, key: &str) -> Option<i32> {
            self.field_str(key)?.trim().parse::<i32>().ok()
        }

        pub fn walk_fields<F>(&self, visitor: &mut F)
        where
            F: FnMut(&[&str], &ClausewitzField),
        {
            let mut path = Vec::new();
            walk_fields_recursive(&self.fields, &mut path, visitor);
        }
    }

    fn walk_fields_recursive<'a, F>(
        fields: &'a [ClausewitzField],
        path: &mut Vec<&'a str>,
        visitor: &mut F,
    ) where
        F: FnMut(&[&str], &ClausewitzField),
    {
        for field in fields {
            visitor(path, field);
            match &field.value {
                ClausewitzVal::Object(children) => {
                    path.push(field.key.as_str());
                    walk_fields_recursive(children, path, visitor);
                    path.pop();
                }
                ClausewitzVal::HeaderBlock(_, inner) => {
                    if let ClausewitzVal::Object(children) = inner.as_ref() {
                        path.push(field.key.as_str());
                        walk_fields_recursive(children, path, visitor);
                        path.pop();
                    }
                }
                ClausewitzVal::Array(items) => {
                    path.push(field.key.as_str());
                    for item in items {
                        if let ClausewitzVal::Object(children) = item {
                            walk_fields_recursive(children, path, visitor);
                        }
                    }
                    path.pop();
                }
                _ => {}
            }
        }
    }

    fn scalar_text(token: &TextToken<'_>) -> Option<String> {
        token
            .as_scalar()
            .map(|s| String::from_utf8_lossy(s.as_bytes()).into_owned())
    }

    fn parse_value(
        loc: &Locations<'_>,
        tokens: &[TextToken<'_>],
        idx: usize,
    ) -> (ClausewitzVal, usize) {
        if idx >= tokens.len() {
            return (ClausewitzVal::Scalar(String::new()), idx);
        }
        match &tokens[idx] {
            TextToken::Unquoted(s) | TextToken::Parameter(s) | TextToken::UndefinedParameter(s) => {
                (
                    ClausewitzVal::Scalar(String::from_utf8_lossy(s.as_bytes()).into_owned()),
                    idx + 1,
                )
            }
            TextToken::Quoted(s) => (
                ClausewitzVal::Quoted(String::from_utf8_lossy(s.as_bytes()).into_owned()),
                idx + 1,
            ),
            TextToken::Header(s) => {
                let header = String::from_utf8_lossy(s.as_bytes()).into_owned();
                let (inner, next_idx) = parse_value(loc, tokens, idx + 1);
                (
                    ClausewitzVal::HeaderBlock(header, Box::new(inner)),
                    next_idx,
                )
            }
            TextToken::Object { end, .. } => {
                let end_idx = (*end).min(tokens.len());
                let (fields, items, _) = parse_object_range(loc, tokens, idx + 1, end_idx);
                if fields.is_empty() && !items.is_empty() {
                    (ClausewitzVal::Array(items), end_idx + 1)
                } else {
                    (ClausewitzVal::Object(fields), end_idx + 1)
                }
            }
            TextToken::Array { end, .. } => {
                let end_idx = (*end).min(tokens.len());
                let (fields, items, _) = parse_object_range(loc, tokens, idx + 1, end_idx);
                if !fields.is_empty() && items.is_empty() {
                    (ClausewitzVal::Object(fields), end_idx + 1)
                } else {
                    (ClausewitzVal::Array(items), end_idx + 1)
                }
            }
            TextToken::End(_) | TextToken::MixedContainer | TextToken::Operator(_) => {
                (ClausewitzVal::Scalar(String::new()), idx + 1)
            }
        }
    }

    fn parse_object_range(
        loc: &Locations<'_>,
        tokens: &[TextToken<'_>],
        mut idx: usize,
        end: usize,
    ) -> (Vec<ClausewitzField>, Vec<ClausewitzVal>, usize) {
        let mut fields = Vec::new();
        let mut items = Vec::new();
        let mut in_array_mode = false;
        while idx < end {
            match &tokens[idx] {
                TextToken::End(_) => {
                    idx += 1;
                    break;
                }
                TextToken::MixedContainer => {
                    in_array_mode = true;
                    idx += 1;
                }
                TextToken::Operator(_) => {
                    idx += 1;
                }
                TextToken::Object { .. } | TextToken::Array { .. } => {
                    let (val, next_idx) = parse_value(loc, tokens, idx);
                    items.push(val);
                    idx = next_idx;
                }
                token if in_array_mode => {
                    if scalar_text(token).is_some() {
                        let (val, next_idx) = parse_value(loc, tokens, idx);
                        items.push(val);
                        idx = next_idx;
                    } else {
                        idx += 1;
                    }
                }
                token => {
                    let Some(key) = scalar_text(token) else {
                        idx += 1;
                        continue;
                    };
                    if idx + 1 >= end {
                        items.push(ClausewitzVal::Scalar(key));
                        idx += 1;
                        continue;
                    }
                    match &tokens[idx + 1] {
                        TextToken::Operator(op) => {
                            let op = ClausewitzOp::from_jomini(*op);
                            let (value, next_idx) = parse_value(loc, tokens, idx + 2);
                            fields.push(ClausewitzField {
                                key,
                                op,
                                value,
                                span: loc.token(token),
                                value_span: tokens.get(idx + 2).and_then(|t| loc.token(t)),
                            });
                            idx = next_idx;
                        }
                        TextToken::End(_) | TextToken::MixedContainer => {
                            items.push(ClausewitzVal::Scalar(key));
                            idx += 1;
                        }
                        _ => {
                            // In jomini, `=` is implicit between key and value unless inside an array.
                            let (value, next_idx) = parse_value(loc, tokens, idx + 1);
                            fields.push(ClausewitzField {
                                span: loc.token(token),
                                value_span: loc.token(&tokens[idx + 1]),
                                key,
                                op: ClausewitzOp::Eq,
                                value,
                            });
                            idx = next_idx;
                        }
                    }
                }
            }
        }
        (fields, items, idx)
    }
}
// A read-only cursor for validation. Fields are pairs of token offsets, never
// copied strings or owned descendants. End offsets let a sibling cursor skip
// arbitrarily large blocks in constant time.
pub(crate) struct ScriptTape<'a> {
    text: &'a str,
    tape: TextTape<'a>,
    lines: std::cell::OnceCell<Vec<usize>>,
}
#[derive(Clone, Copy)]
pub(crate) struct Fields<'a> {
    doc: &'a ScriptTape<'a>,
    pos: usize,
    end: usize,
    mixed: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct Field<'a> {
    doc: &'a ScriptTape<'a>,
    at: usize,
    value: usize,
    next: usize,
    pub key: &'a str,
    pub op: ClausewitzOp,
}
impl<'a> ScriptTape<'a> {
    pub(crate) fn parse(
        text: &'a str,
        cancel: &dyn crate::CancelProbe,
    ) -> EngineResult<Option<Self>> {
        cancel.check()?;
        let Ok(tape) = TextTape::from_slice(text.as_bytes()) else {
            return Ok(None);
        };
        cancel.check()?;
        // Preserve the owned AST's depth limit before publishing any findings.
        let mut depth = 0usize;
        for chunk in tape.tokens().chunks(2048) {
            cancel.check()?;
            for token in chunk {
                match token {
                    TextToken::Object { .. } | TextToken::Array { .. } => {
                        depth += 1;
                        if depth > 128 {
                            return Ok(None);
                        }
                    }
                    TextToken::End(_) => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
        }
        Ok(Some(Self {
            text,
            tape,
            lines: Default::default(),
        }))
    }
    pub(crate) fn fields(&self) -> Fields<'_> {
        Fields {
            doc: self,
            pos: 0,
            end: self.tape.tokens().len(),
            mixed: false,
        }
    }
    fn scalar(&self, at: usize) -> Option<&str> {
        let scalar = self.tape.tokens().get(at)?.as_scalar()?;
        let bytes = scalar.as_bytes();
        let start = (bytes.as_ptr() as usize).checked_sub(self.text.as_ptr() as usize)?;
        self.text.get(start..start + bytes.len())
    }
    pub(crate) fn span(&self, part: &str) -> Option<SourceSpan> {
        let start = (part.as_ptr() as usize).checked_sub(self.text.as_ptr() as usize)?;
        let end = start.checked_add(part.len())?;
        self.text.get(start..end)?;
        let lines = self.lines.get_or_init(|| {
            let mut lines = vec![usize::from(self.tape.utf8_bom()) * 3];
            lines.extend(self.text.match_indices('\n').map(|(i, _)| i + 1));
            lines
        });
        let line = lines.partition_point(|&offset| offset <= start);
        let base = *lines.get(line.checked_sub(1)?)?;
        Some(SourceSpan {
            line,
            column: 1 + self.text[base..start].chars().count(),
            byte_start: start,
            byte_end: end,
        })
    }
    pub(crate) fn set_lines(&self, lines: Vec<usize>) {
        let _ = self.lines.set(lines);
    }
    fn after(&self, at: usize) -> usize {
        match self.tape.tokens().get(at) {
            Some(TextToken::Object { end, .. } | TextToken::Array { end, .. }) => *end + 1,
            Some(TextToken::Header(_)) => self.after(at + 1),
            _ => at + 1,
        }
    }
}
impl<'a> Iterator for Fields<'a> {
    type Item = Field<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        let doc = self.doc;
        let tokens = doc.tape.tokens();
        while self.pos < self.end {
            let at = self.pos;
            match tokens.get(at)? {
                TextToken::End(_) => {
                    self.pos = self.end;
                    return None;
                }
                TextToken::MixedContainer => {
                    self.mixed = true;
                    self.pos += 1;
                    continue;
                }
                TextToken::Operator(_) => {
                    self.pos += 1;
                    continue;
                }
                TextToken::Object { .. } | TextToken::Array { .. } => {
                    self.pos = doc.after(at);
                    continue;
                }
                _ if self.mixed => {
                    self.pos = doc.after(at);
                    continue;
                }
                _ => {}
            }
            if at + 1 >= self.end {
                return None;
            }
            let Some(key) = doc.scalar(at) else {
                self.pos += 1;
                continue;
            };
            let (op, value) = match tokens.get(at + 1)? {
                TextToken::Operator(op) => (ClausewitzOp::from_jomini(*op), at + 2),
                TextToken::End(_) | TextToken::MixedContainer => {
                    self.pos += 1;
                    continue;
                }
                _ => (ClausewitzOp::Eq, at + 1),
            };
            self.pos = doc.after(value);
            return Some(Field {
                doc,
                at,
                key,
                op,
                value,
                next: self.pos,
            });
        }
        None
    }
}
impl<'a> Field<'a> {
    pub(crate) fn span(self) -> Option<SourceSpan> {
        self.doc.span(self.key)
    }
    pub(crate) fn value_span(self) -> Option<SourceSpan> {
        self.doc.span(self.scalar()?)
    }
    pub(crate) fn scalar(self) -> Option<&'a str> {
        if matches!(
            self.doc.tape.tokens().get(self.value),
            Some(TextToken::Header(_))
        ) {
            return None;
        }
        self.doc.scalar(self.value)
    }
    /// Bare list elements are values, not key/value pairs. Reject nested or
    /// mixed lists rather than interpreting their keys as additional values.
    pub(crate) fn scalar_list(self) -> Option<impl Iterator<Item = &'a str>> {
        let TextToken::Array { end, .. } = self.doc.tape.tokens().get(self.value)? else {
            return None;
        };
        let items = self.value + 1..*end;
        if !items.clone().all(|at| self.doc.scalar(at).is_some()) {
            return None;
        }
        Some(items.filter_map(move |at| self.doc.scalar(at)))
    }
    pub(crate) fn children(self) -> Option<Fields<'a>> {
        let value = self.value;
        match self.doc.tape.tokens().get(value)? {
            TextToken::Object { end, .. } | TextToken::Array { end, .. } => Some(Fields {
                doc: self.doc,
                pos: value + 1,
                end: *end,
                mixed: false,
            }),
            _ => None,
        }
    }
    pub(crate) fn field(self, key: &str) -> Option<Self> {
        self.children()?.find(|f| f.key.eq_ignore_ascii_case(key))
    }
    pub(crate) fn field_str(self, key: &str) -> Option<&'a str> {
        self.field(key)?.scalar()
    }
    pub(crate) fn only(self) -> Fields<'a> {
        Fields {
            doc: self.doc,
            pos: self.at,
            end: self.next,
            mixed: false,
        }
    }
}

impl<'a> Field<'a> {
    fn after_key(self, raw: &str) -> usize {
        crate::clausewitz_script::skip_ws_and_comments(
            raw,
            self.key.as_ptr() as usize - raw.as_ptr() as usize + self.key.len(),
        )
    }
    pub(crate) fn assignment(self, raw: &str) -> bool {
        self.op == ClausewitzOp::Eq && raw.as_bytes().get(self.after_key(raw)) == Some(&b'=')
    }
    pub(crate) fn body(self, raw: &'a str) -> Option<&'a str> {
        block_at(raw, self.key)
    }
}
pub(crate) fn block_at<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let mut at = crate::clausewitz_script::skip_ws_and_comments(
        raw,
        key.as_ptr() as usize - raw.as_ptr() as usize + key.len(),
    );
    if raw.as_bytes().get(at) == Some(&b'=') {
        at = crate::clausewitz_script::skip_ws_and_comments(raw, at + 1);
    }
    crate::clausewitz_script::braced_slice_at(raw, at).map(|(block, _)| block)
}
