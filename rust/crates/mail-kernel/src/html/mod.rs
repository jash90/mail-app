//! The page that shows all messages of a thread in one web view.
//!
//! Mail is written by strangers, so three things keep it in its place: the
//! markup is reduced to a list of allowed elements ([`sanitize`]), each message
//! lives in a shadow tree of its own, so its styles reach nothing else, and the
//! page forbids scripts, forms and frames. The web view turns scripts off too.
//! Markup that would blow up is not shown at all, only the text of the mail.

mod measure;
mod page;
mod sanitize;
mod style;

pub use page::{LinkTarget, PageMessage, thread_page};
pub use sanitize::sanitize;

/// Escapes text for an element or a quoted attribute.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}
