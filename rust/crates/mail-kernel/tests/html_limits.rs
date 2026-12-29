//! A small mail must not turn into a huge page, or keep the app busy.

use mail_kernel::html::{LinkTarget, PageMessage, thread_page};

const TEXT: &str = "Sama treść";

fn page(html: &str) -> String {
    let message = PageMessage {
        html,
        text: TEXT,
        is_mine: false,
        is_newsletter: false,
        is_auto_reply: false,
        sent: "2h ago",
    };
    thread_page(&[message], LinkTarget::SameView)
}

fn shows_text(page: &str) -> bool {
    page.contains(&format!("<pre>{TEXT}</pre>"))
}

fn fonts(count: usize) -> String {
    (0..count).map(|it| format!("<font size={it}>")).collect()
}

/// Without a limit these take up to four seconds of a fast processor or make a
/// page of up to 196 MB.
#[test]
fn hostile_markup_gives_way_to_the_text() {
    let long = "x".repeat(20_000);
    for (name, html) in [
        ("never closed", "<div>".repeat(40_000)),
        (
            "all closed",
            "<div>".repeat(20_000) + &"</div>".repeat(20_000),
        ),
        // A parser ignores these ends, so counting tags finds nothing
        ("closed by another name", "<div></span>".repeat(20_000)),
        (
            "formatting in every paragraph",
            (0..4_000)
                .map(|it| format!("<font size={it}><p>"))
                .collect(),
        ),
        // Never more than 402 elements are open, but every paragraph makes
        // all of them again
        (
            "the same formatting again",
            format!("<p>{}{}", fonts(400), "<p>x".repeat(10_000)),
        ),
        (
            "tags without attributes again",
            format!(
                "<p>{}{}",
                "<b><i><u><s><em>".repeat(3),
                "<p>x".repeat(20_000)
            ),
        ),
        (
            "a long attribute again",
            format!("<p><font title={long}>{}", "<p>x".repeat(5_000)),
        ),
    ] {
        let page = page(&html);
        assert!(shows_text(&page), "{name}");
        assert!(page.len() < 5_000, "{name}: {}", page.len());
    }
}

#[test]
fn sloppy_markup_keeps_its_look() {
    let old_style =
        "<p><font face=\"Arial, Helvetica, sans-serif\" size=\"2\" color=\"#333333\"><b><i>";
    for (name, html) in [
        (
            "tables of a newsletter",
            "<table><tr><td>".repeat(60) + "Oferta" + &"</td></tr></table>".repeat(60),
        ),
        ("paragraphs", "<p>Oferta".repeat(5_000)),
        ("lines", "Oferta<br>".repeat(20_000)),
        ("list", format!("<ul>{}</ul>", "<li>Oferta".repeat(5_000))),
        (
            "rows",
            format!("<table>{}</table>", "<tr><td>Oferta<td>5 zł".repeat(3_000)),
        ),
        ("quotes of a long talk", "<blockquote>Oferta".repeat(100)),
        (
            "formatting that nobody closed",
            old_style.to_owned() + &"<p>Oferta na dziś i jutro.".repeat(20_000),
        ),
        (
            "another font in every paragraph",
            (0..200)
                .map(|it| format!("<p><font size={}>Oferta", it % 20))
                .collect(),
        ),
        (
            "picture in the mail",
            format!(
                "<img src=\"data:image/png;base64,{}\">Oferta",
                "A".repeat(500_000)
            ),
        ),
    ] {
        let page = page(&html);
        assert!(!shows_text(&page), "{name}");
        assert!(page.contains("Oferta"), "{name}");
    }
}

/// Browsers put what is nested deeper than 512 elements side by side.
#[test]
fn nesting_ends_where_browsers_end_it() {
    let around_a_table = "<div>".repeat(300) + "<table>";
    for (name, start, start_depth, unit, unit_depth) in [
        ("blocks", "", 0, "<div>", 1),
        ("tables, which get a body", "", 0, "<table><tr><td>", 4),
        (
            "blocks a table pushes out",
            &around_a_table,
            300,
            "<div>",
            1,
        ),
        ("templates", "", 0, "<template><div>", 2),
        ("drawings", "<svg>", 1, "<g>", 1),
    ] {
        let nested = |depth: usize| {
            let units = unit.repeat((depth - start_depth) / unit_depth);
            page(&format!("{start}{units}Oferta"))
        };
        assert!(!shows_text(&nested(500)), "{name}");
        assert!(shows_text(&nested(520)), "{name}");
    }
}
