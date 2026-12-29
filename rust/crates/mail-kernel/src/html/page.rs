//! Puts the messages of a thread together into one page.

use super::{escape, sanitize, style};
use std::fmt::Write;

/// Pictures, fonts and style sheets load from the web as they do in the
/// current app. Everything that could run or send something is off.
const POLICY: &str = "default-src 'none'; img-src http: https: data:; media-src http: https:; \
    style-src 'unsafe-inline' http: https:; font-src http: https: data:; \
    form-action 'none'; base-uri 'none'";

/// Where a link opens before the shell gets to see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkTarget {
    /// The native shells stop the navigation and hand the link to the system.
    SameView,
    /// In a browser a new tab is the way out of the frame.
    NewTab,
}

/// What the page shows of one message.
#[derive(Clone, Copy, Debug)]
pub struct PageMessage<'a> {
    pub html: &'a str,
    /// Shown when there is no `html`, or none that can be shown.
    pub text: &'a str,
    pub is_mine: bool,
    pub is_newsletter: bool,
    pub is_auto_reply: bool,
    /// When it was sent, ready to show.
    pub sent: &'a str,
}

/// The page of a thread, messages in the given order.
pub fn thread_page(messages: &[PageMessage<'_>], links: LinkTarget) -> String {
    let base = match links {
        LinkTarget::SameView => "",
        LinkTarget::NewTab => "<base target=\"_blank\">",
    };
    let mut page = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"{POLICY}\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1, maximum-scale=1\">\
         {base}<style>{}</style></head><body>",
        style::PAGE
    );
    for message in messages {
        push_message(&mut page, message);
    }
    page.push_str("</body></html>");
    page
}

fn push_message(page: &mut String, message: &PageMessage<'_>) {
    let mine = if message.is_mine { " mine" } else { "" };
    let mut badges = String::new();
    if message.is_newsletter {
        badges.push_str("<span class=\"badge newsletter\">Newsletter</span>");
    }
    if message.is_auto_reply {
        badges.push_str("<span class=\"badge auto-reply\">Auto-reply</span>");
    }
    // The box is outside the shadow tree on purpose: a mail can restyle its
    // host with `:host`, but not the element that holds it in place.
    write!(
        page,
        "<article class=\"message{mine}\"><div class=\"box\"><div>\
         <template shadowrootmode=\"open\"><style>{}</style><div class=\"mail\">{}</div></template>\
         </div></div><div class=\"meta\">{badges}<span>{}</span></div></article>",
        style::MAIL,
        body_markup(message),
        escape(message.sent),
    )
    .expect("writing to a string");
}

/// The current app shows a mail without HTML as an empty box; here its text
/// stands in, with its line breaks.
fn body_markup(message: &PageMessage<'_>) -> String {
    let html = Some(message.html).filter(|it| !it.trim().is_empty());
    html.and_then(sanitize)
        .unwrap_or_else(|| format!("<pre>{}</pre>", escape(message.text)))
}
