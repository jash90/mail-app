//! Text of a mail made ready to show.

use crate::encoding::{decode_html_entities, fix_text_encoding};
use crate::gmail::Header;
use crate::mime::header;

/// The value of a header, or `fallback` when it is missing or empty.
pub fn clean_header_text(headers: &[Header], name: &str, fallback: &str) -> String {
    let value = header(headers, name).filter(|it| !it.is_empty());
    fix_text_encoding(value.unwrap_or(fallback))
}

pub fn clean_snippet(snippet: &str) -> String {
    decode_html_entities(snippet)
}
