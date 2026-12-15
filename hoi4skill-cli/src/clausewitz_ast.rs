//! Jomini-backed Clausewitz AST parser and structured traversal helpers.
//!
//! Uses `jomini::TextTape` so comments (`# ...`), quoted strings, UTF-8 BOM,
//! and Clausewitz operators (`=`, `<`, `<=`, `>`, `>=`, `!=`, `?=`) are
//! handled consistently with Paradox's engine parser.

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

#[derive(Clone, Debug, PartialEq)]
pub struct ClausewitzField {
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

    pub fn field_i32(&self, key: &str) -> Option<i32> {
        self.field_str(key)?.trim().parse::<i32>().ok()
    }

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
    pub fn parse(text: &str) -> Result<Self, String> {
        let tape = TextTape::from_slice(text.as_bytes())
            .map_err(|err| format!("Clausewitz parse error: {err}"))?;
        let tokens = tape.tokens();
        let (fields, items, _) = parse_object_range(tokens, 0, tokens.len());
        Ok(Self {
            utf8_bom: tape.utf8_bom(),
            fields,
            items,
        })
    }

    pub fn top_level_blocks<'a>(&'a self, name: &'a str) -> Vec<&'a [ClausewitzField]> {
        self.fields
            .iter()
            .filter(|field| field.key.eq_ignore_ascii_case(name))
            .filter_map(|field| field.value.as_object())
            .collect()
    }

    pub fn field_str(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|field| field.key.eq_ignore_ascii_case(key))
            .and_then(|field| field.value.as_str())
    }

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

fn parse_value(tokens: &[TextToken<'_>], idx: usize) -> (ClausewitzVal, usize) {
    if idx >= tokens.len() {
        return (ClausewitzVal::Scalar(String::new()), idx);
    }
    match &tokens[idx] {
        TextToken::Unquoted(s) | TextToken::Parameter(s) | TextToken::UndefinedParameter(s) => (
            ClausewitzVal::Scalar(String::from_utf8_lossy(s.as_bytes()).into_owned()),
            idx + 1,
        ),
        TextToken::Quoted(s) => (
            ClausewitzVal::Quoted(String::from_utf8_lossy(s.as_bytes()).into_owned()),
            idx + 1,
        ),
        TextToken::Header(s) => {
            let header = String::from_utf8_lossy(s.as_bytes()).into_owned();
            let (inner, next_idx) = parse_value(tokens, idx + 1);
            (
                ClausewitzVal::HeaderBlock(header, Box::new(inner)),
                next_idx,
            )
        }
        TextToken::Object { end, .. } => {
            let end_idx = (*end).min(tokens.len());
            let (fields, items, _) = parse_object_range(tokens, idx + 1, end_idx);
            if fields.is_empty() && !items.is_empty() {
                (ClausewitzVal::Array(items), end_idx + 1)
            } else {
                (ClausewitzVal::Object(fields), end_idx + 1)
            }
        }
        TextToken::Array { end, .. } => {
            let end_idx = (*end).min(tokens.len());
            let (fields, items, _) = parse_object_range(tokens, idx + 1, end_idx);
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
                let (val, next_idx) = parse_value(tokens, idx);
                items.push(val);
                idx = next_idx;
            }
            token if in_array_mode => {
                if scalar_text(token).is_some() {
                    let (val, next_idx) = parse_value(tokens, idx);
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
                        let (value, next_idx) = parse_value(tokens, idx + 2);
                        fields.push(ClausewitzField { key, op, value });
                        idx = next_idx;
                    }
                    TextToken::End(_) | TextToken::MixedContainer => {
                        items.push(ClausewitzVal::Scalar(key));
                        idx += 1;
                    }
                    _ => {
                        // In jomini, `=` is implicit between key and value unless inside an array.
                        let (value, next_idx) = parse_value(tokens, idx + 1);
                        fields.push(ClausewitzField {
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
