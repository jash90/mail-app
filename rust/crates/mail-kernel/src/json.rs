//! JSON the way `JSON.parse` of JavaScript takes it.

use serde::de::DeserializeOwned;
use std::borrow::Cow;

/// Reads an answer of the API. A text that was cut in the middle of an emoji
/// holds half of a surrogate pair, for which serde_json refuses the whole
/// answer. Here the half becomes U+FFFD.
pub fn from_json<T: DeserializeOwned>(text: &str) -> serde_json::Result<T> {
    serde_json::from_str(&without_halves(text))
}

/// `\ud83d`, for example.
const ESCAPE_LENGTH: usize = 6;

fn without_halves(json: &str) -> Cow<'_, str> {
    let bytes = json.as_bytes();
    let mut fixed = String::new();
    let mut copied = 0;
    let mut at = 0;
    while let Some(distance) = bytes[at..].iter().position(|it| *it == b'\\') {
        let start = at + distance;
        let Some(unit) = escaped_unit(&bytes[start..]) else {
            // The character after a backslash may be a backslash itself
            at = bytes.len().min(start + 2);
            continue;
        };
        at = start + ESCAPE_LENGTH;
        let is_pair = matches!(unit, 0xd800..0xdc00)
            && matches!(escaped_unit(&bytes[at..]), Some(0xdc00..0xe000));
        if is_pair {
            at += ESCAPE_LENGTH;
        } else if matches!(unit, 0xd800..0xe000) {
            fixed.push_str(&json[copied..start]);
            fixed.push_str("\\ufffd");
            copied = at;
        }
    }
    if copied == 0 {
        return Cow::Borrowed(json);
    }
    fixed.push_str(&json[copied..]);
    Cow::Owned(fixed)
}

/// The UTF-16 code unit that an escape at the start of the text stands for.
fn escaped_unit(text: &[u8]) -> Option<u16> {
    let digits = text.strip_prefix(b"\\u")?.get(..4)?;
    digits.iter().try_fold(0, |unit, digit| {
        let value = char::from(*digit).to_digit(16)?;
        Some(unit << 4 | value as u16)
    })
}
