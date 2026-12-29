//! What a mail may bring into the page, and what it may not.

use mail_kernel::html::{LinkTarget, PageMessage, sanitize, thread_page};

const PLAIN: PageMessage<'static> = PageMessage {
    html: "",
    text: "",
    is_mine: false,
    is_newsletter: false,
    is_auto_reply: false,
    sent: "2h ago",
};

fn page(html: &str) -> String {
    thread_page(&[PageMessage { html, ..PLAIN }], LinkTarget::SameView)
}

#[test]
fn nothing_that_runs_or_frames_survives() {
    let hostile = r#"<p onclick="x()" onload=y()>Hej</p><script>document.title='x'</script>
        <iframe src="https://example.com"></iframe><object data="a"></object><embed src="b">
        <form action="https://example.com"><input name="password"><button>Go</button></form>
        <base href="https://example.com/"><meta http-equiv="refresh" content="0;url=https://example.com">
        <link rel="stylesheet" href="https://example.com/a.css"><svg onload="x()"></svg>
        <a href="javascript:alert(1)">link</a><a href="intent://x">app</a>"#;
    let clean = sanitize(hostile).expect("markup");
    for bad in [
        "script",
        "iframe",
        "object",
        "embed",
        "<form",
        "<input",
        "<button",
        "<base",
        "<meta",
        "<link",
        "<svg",
        "onclick",
        "onload",
        "javascript:",
        "intent:",
        "document.title",
    ] {
        assert!(!clean.contains(bad), "{bad} in {clean}");
    }
    assert!(clean.contains("<p>Hej</p>"));
}

#[test]
fn the_look_of_a_newsletter_survives() {
    let html = r##"<style>.lead{font-size:22px}</style><table width="600" bgcolor="#ffffff" cellpadding="8" align="center">
        <tr><td class="lead" style="padding:20px" valign="top"><font color="red" face="Arial">Hej</font></td></tr></table>
        <img src="data:image/png;base64,AAAA" width="20" alt="logo"><a href="https://example.com/a?b=1&amp;c=2">Czytaj</a>"##;
    let clean = sanitize(html).expect("markup");
    for good in [
        "<style>.lead{font-size:22px}</style>",
        "width=\"600\"",
        "bgcolor=\"#ffffff\"",
        "cellpadding=\"8\"",
        "class=\"lead\"",
        "style=\"padding:20px\"",
        "face=\"Arial\"",
        "src=\"data:image/png;base64,AAAA\"",
        "href=\"https://example.com/a?b=1&amp;c=2\"",
    ] {
        assert!(clean.contains(good), "{good} not in {clean}");
    }
}

#[test]
fn the_title_of_a_mail_is_not_part_of_its_text() {
    let html = "<html><head><title>Tytuł</title></head><body><p>Hej</p></body></html>";
    assert_eq!(sanitize(html).as_deref(), Some("<p>Hej</p>"));
}

/// They would lead into the app itself: a click opens it once more in a browser
/// and empties the page in WebKit.
#[test]
fn an_address_without_a_host_is_dropped() {
    for url in [
        "",
        " ",
        "#top",
        "?code=1",
        "/login",
        "page.html",
        "\\\\example.com",
    ] {
        let html = format!("<a href=\"{url}\">Hej</a><img src=\"{url}\">");
        let clean = sanitize(&html).expect("markup");
        assert!(!clean.contains("href"), "{url}: {clean}");
        assert!(!clean.contains("src"), "{url}: {clean}");
    }
}

#[test]
fn an_address_that_only_lacks_the_scheme_gets_one() {
    let html = r#"<a href="//example.com/a">Hej</a><img src="//example.com/b.png">"#;
    let clean = sanitize(html).expect("markup");
    assert!(clean.contains(r#"href="https://example.com/a""#), "{clean}");
    assert!(
        clean.contains(r#"src="https://example.com/b.png""#),
        "{clean}"
    );
}

/// Else a black mail gets a white scroll bar.
#[test]
fn the_page_asks_for_dark_controls() {
    assert!(page("<p>Hej</p>").contains(":root{color-scheme:dark}"));
}

/// An iPhone enlarges the text of a page when it lies on its side.
#[test]
fn text_keeps_its_size_when_a_phone_is_turned() {
    assert!(page("<p>Hej</p>").contains("html{-webkit-text-size-adjust:100%}"));
}

/// `:host { position: fixed !important }` in a mail beats every rule of the
/// page and would leave its box empty. An element without a box of its own
/// has no position. Seen in WebKit with `golden/extra/hostile.html`.
#[test]
fn a_mail_cannot_take_its_host_out_of_the_box() {
    assert!(page("<p>Hej</p>").contains(".box>div{display:contents}"));
}

#[test]
fn a_mail_cannot_leave_its_shadow_tree() {
    for breakout in [
        "</template></div></div><h1>outside</h1>",
        "<template><h1>inside</h1>",
        "</div></div></div></article></body></html><h1>outside</h1>",
        "<!-- <h1>never closed",
        "<style>p{color:red}</template><h1>text of the style element</h1>",
        "<textarea><h1>never closed",
        "<plaintext><h1>never closed",
    ] {
        let page = page(breakout);
        assert_eq!(page.matches("<template").count(), 1, "{page}");
        assert_eq!(page.matches("</article>").count(), 1, "{page}");
        assert!(page.ends_with("</body></html>"), "{page}");
        // What follows the mail is still the line with the time.
        let end = page
            .rfind("</div></template>")
            .expect("the end of the shadow tree");
        assert!(page[end..].contains("<span>2h ago</span>"), "{page}");
    }
}

#[test]
fn a_mail_without_html_shows_its_escaped_text() {
    let text = "Cześć,\n\n1 < 2 & <b>nie</b>";
    let page = thread_page(&[PageMessage { text, ..PLAIN }], LinkTarget::SameView);
    assert!(page.contains("<pre>Cześć,\n\n1 &lt; 2 &amp; &lt;b&gt;nie&lt;/b&gt;</pre>"));
    let blank = thread_page(
        &[PageMessage {
            html: " \n",
            text,
            ..PLAIN
        }],
        LinkTarget::SameView,
    );
    assert!(blank.contains("<pre>Cześć,"));
}

#[test]
fn messages_keep_their_order_side_and_badges() {
    let messages = [
        PageMessage {
            html: "<p>one</p>",
            is_newsletter: true,
            ..PLAIN
        },
        PageMessage {
            html: "<p>two</p>",
            is_mine: true,
            is_auto_reply: true,
            sent: "Just now",
            ..PLAIN
        },
    ];
    let page = thread_page(&messages, LinkTarget::NewTab);
    assert!(page.find("one").unwrap() < page.find("two").unwrap());
    assert!(page.contains("class=\"message mine\""));
    assert!(page.contains(">Newsletter</span><span>2h ago</span>"));
    assert!(page.contains(">Auto-reply</span><span>Just now</span>"));
    assert!(page.contains("<base target=\"_blank\">"));
    assert!(!page.contains("<script"));
}
