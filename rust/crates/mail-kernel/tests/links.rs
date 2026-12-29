//! Which links of a mail reach the system.

use mail_kernel::links::{is_allowed_link, link_to_open};

#[test]
fn links_to_pages_mail_and_phones_open() {
    for url in [
        "http://example.com",
        "https://example.com/oferta?utm_source=newsletter&id=7#top",
        "HTTPS://EXAMPLE.COM/",
        "Http://example.com:8080/a|b?q={x}",
        "https://żółw.example.com/ścieżka",
        "https://[::1]/",
        "mailto:jan@example.com",
        "MailTo:jan@example.com?subject=Hej%20Jan",
        "tel:+48123456789",
        "TEL:112",
    ] {
        assert!(is_allowed_link(url), "{url}");
    }
}

#[test]
fn other_schemes_stay_closed() {
    for url in [
        "javascript:alert(1)",
        "JavaScript:alert(1)//https://example.com",
        "data:text/html,<p>",
        "file:///etc/passwd",
        "intent://x#Intent;end",
        "about:blank",
        "blob:https://example.com/1",
        "view-source:https://example.com",
        "ftp://example.com",
        "sms:112",
        "cid:logo",
        "xhttps://example.com",
        "https2://example.com",
        "\u{ff48}ttps://example.com",
    ] {
        assert!(!is_allowed_link(url), "{url}");
    }
}

#[test]
fn a_link_has_to_lead_somewhere() {
    for url in [
        "",
        ":",
        "https",
        "https:",
        "https:example.com",
        "https://",
        "https:///path",
        "https://?q=1",
        "https://#top",
        "//example.com",
        "/path",
        "#top",
        "example.com",
        "mailto:",
        "tel:",
    ] {
        assert!(!is_allowed_link(url), "{url}");
    }
}

#[test]
fn nothing_can_break_out_of_a_link() {
    for url in [
        " https://example.com",
        "https://example.com ",
        "https://example.com/a b",
        "https://example.com/\nX",
        "\thttps://example.com",
        "java\nscript:alert(1)",
        "https://example.com/\0",
        "https://example.com/\u{85}",
        "https://example.com/\u{2028}",
        "mailto:jan@example.com\" --option",
        "mailto:\"jan@example.com",
        "https://example.com/<b>",
    ] {
        assert!(!is_allowed_link(url), "{url:?}");
    }
}

/// Chromium hands over what stands in the mail. WebKit has escaped it already.
#[test]
fn what_a_web_view_leaves_in_a_link_is_escaped() {
    for (link, opened) in [
        ("tel:+48 22 123 45 67", "tel:+48%2022%20123%2045%2067"),
        ("tel:+48%2022%20123", "tel:+48%2022%20123"),
        ("tel:(22) 123-45-67", "tel:(22)%20123-45-67"),
        (
            "mailto:Jan Kowalski <jan@example.com>",
            "mailto:Jan%20Kowalski%20%3Cjan@example.com%3E",
        ),
        ("mailto:\"jan\"@example.com", "mailto:%22jan%22@example.com"),
        (
            "https://example.com/ż?a=1&b=2#c",
            "https://example.com/ż?a=1&b=2#c",
        ),
    ] {
        assert_eq!(link_to_open(link).as_deref(), Some(opened));
        assert!(is_allowed_link(opened), "{opened}");
    }
}

#[test]
fn escaping_lets_no_other_link_out() {
    for link in [
        "",
        "tel:",
        "javascript:alert(1)",
        "java script:alert(\"1\")",
        "intent://x y",
        " https://example.com",
        "https:// <b>\n",
        "tel:112\0",
        "tel:1\u{a0}2",
    ] {
        assert_eq!(link_to_open(link), None, "{link:?}");
    }
}
