//! Engine-compatible Clausewitz syntax adjudication.
//!
//! HOI4 accepts EOF-terminated objects and ignores surplus closing braces while
//! still rejecting lexical failures such as unterminated quoted strings. Use
//! the mature Jomini parser to adjudicate only diagnostics raised by the
//! balanced-brace checker. Running it over every imported file would reject
//! valid HOI4 parameter syntax and non-script `.txt` resources.

pub(crate) fn engine_accepts_clausewitz_text(text: &str) -> bool {
    jomini::TextTape::from_slice(text.as_bytes()).is_ok()
}
