//! Ordered v1 flags reports.

#[derive(serde::Serialize)]
pub(super) struct FlagImageImport<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub executed: bool,
    pub overwrite: bool,
    pub source: &'a str,
    pub source_width: Option<u32>,
    pub source_height: Option<u32>,
    pub mod_root: &'a str,
    pub flag_id: &'a str,
    pub outputs: Vec<FlagOutputView<'a>>,
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct FlagOutputView<'a> {
    pub kind: &'a str,
    pub path: std::borrow::Cow<'a, str>,
    pub width: u32,
    pub height: u32,
    pub written: bool,
    pub exists_after: bool,
}
