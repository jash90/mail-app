//! Reduces the markup of a mail to what may be shown.

use super::measure::is_reasonable;
use ammonia::{Builder, UrlRelative};
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::LazyLock;

/// Elements beyond the defaults of ammonia that mail layouts rely on.
const EXTRA_ELEMENTS: [&str; 12] = [
    "address", "big", "center", "font", "footer", "header", "main", "section", "style", "tt", "u",
    "wbr",
];

/// Presentational attributes, allowed on every element.
const ATTRIBUTES: [&str; 20] = [
    "align",
    "alt",
    "background",
    "bgcolor",
    "border",
    "cellpadding",
    "cellspacing",
    "class",
    "color",
    "dir",
    "face",
    "height",
    "id",
    "lang",
    "nowrap",
    "size",
    "style",
    "title",
    "valign",
    "width",
];

/// `cid:` pictures stay broken, as they are in the current app.
const URL_SCHEMES: [&str; 6] = ["cid", "data", "http", "https", "mailto", "tel"];

static SANITIZER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut builder = Builder::default();
    // `style` is an element whose text ammonia drops unless told otherwise.
    // What it can reach is limited by the shadow tree around the mail.
    builder
        .rm_clean_content_tags(["style"])
        .add_clean_content_tags(["title"])
        .add_tags(EXTRA_ELEMENTS)
        .add_generic_attributes(ATTRIBUTES)
        .url_schemes(HashSet::from(URL_SCHEMES))
        .url_relative(UrlRelative::Custom(Box::new(with_scheme)));
    builder
});

/// A mail has no address of its own, so one without a host would lead into the
/// app: a click opens it again in a browser and empties the page in WebKit.
fn with_scheme(url: &str) -> Option<Cow<'_, str>> {
    let has_host = url.trim_start().starts_with("//");
    has_host.then(|| format!("https:{}", url.trim_start()).into())
}

/// The markup of a mail without scripts, frames, forms and event handlers. The
/// result is well formed: it closes every element it opens. `None` when a small
/// mail would make a huge page.
pub fn sanitize(html: &str) -> Option<String> {
    is_reasonable(html).then(|| SANITIZER.clean(html).to_string())
}
