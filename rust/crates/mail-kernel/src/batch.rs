//! The answer to a batch request: many HTTP answers in one.

use crate::js;
use crate::json::from_json;
use regex_lite::Regex;
use serde_json::Value;
use std::sync::LazyLock;

/// The answer to one request of the batch.
#[derive(Clone, Debug, PartialEq)]
pub struct BatchPart {
    /// 0 when the part has no HTTP status line.
    pub status: u16,
    /// `None` when there is no JSON object in the part, or a broken one.
    pub body: Option<Value>,
    /// The id that the request was sent with.
    pub content_id: Option<String>,
}

static CONTENT_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)Content-ID:\s*<?\s*response-([^\r\n]*?)\s*>").expect("a valid expression")
});

static STATUS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"HTTP/1\.1\s+([0-9]{3})").expect("a valid expression"));

/// Takes a `multipart/mixed` answer apart.
pub fn parse_multipart_response(text: &str, boundary: &str) -> Vec<BatchPart> {
    text.split(&format!("--{boundary}"))
        // The last boundary is followed by two more hyphens
        .filter(|part| !matches!(js::trim(part), "" | "--"))
        .map(parse_part)
        .collect()
}

fn parse_part(part: &str) -> BatchPart {
    let status = STATUS.captures(part).and_then(|it| it[1].parse().ok());
    let content_id = CONTENT_ID.captures(part);
    BatchPart {
        status: status.unwrap_or(0),
        body: json_object(part),
        content_id: content_id.map(|it| js::trim(&it[1]).to_owned()),
    }
}

fn json_object(part: &str) -> Option<Value> {
    let object = part.get(part.find('{')?..=part.rfind('}')?)?;
    from_json(object).ok()
}
