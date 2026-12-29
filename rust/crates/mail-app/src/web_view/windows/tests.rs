use super::{Pages, is_own_page, stays_in_page};
use std::borrow::Cow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_A, VK_C, VK_CONTROL, VK_DOWN, VK_END, VK_ESCAPE, VK_F, VK_F4, VK_F5, VK_INSERT,
    VK_MENU, VK_NEXT, VK_OEM_MINUS, VK_OEM_PLUS, VK_P, VK_R, VK_SHIFT, VK_SPACE, VK_TAB,
};
use wry::http::{Response, Uri};

const NONE: (bool, bool) = (false, false);
const CTRL: (bool, bool) = (true, false);
const ALT: (bool, bool) = (false, true);

/// Asks for an address in the way wry passes it on.
fn ask(pages: &Pages, address: &str) -> Response<Cow<'static, [u8]>> {
    let address: Uri = address.parse().unwrap();
    pages.answer(address.path())
}

fn stays(key: VIRTUAL_KEY, (has_ctrl, has_alt): (bool, bool)) -> bool {
    stays_in_page(key, has_ctrl, has_alt)
}

#[test]
fn keys_that_read_and_copy_stay_in_the_page() {
    for key in [VK_DOWN, VK_NEXT, VK_END, VK_SPACE, VK_TAB] {
        assert!(stays(key, NONE), "{key:?}");
    }
    for key in [VK_C, VK_A, VK_INSERT, VK_END] {
        assert!(stays(key, CTRL), "Ctrl+{key:?}");
    }
}

#[test]
fn everything_else_goes_to_the_window() {
    for key in [VK_ESCAPE, VK_F5, VK_INSERT] {
        assert!(!stays(key, NONE), "{key:?}");
    }
    // Among them what a browser would do: search, print, load again
    for key in [VK_OEM_PLUS, VK_OEM_MINUS, VK_F, VK_P, VK_R] {
        assert!(!stays(key, CTRL), "Ctrl+{key:?}");
    }
    // Closing the window, and its menu
    for key in [VK_F4, VK_SPACE] {
        assert!(!stays(key, ALT), "Alt+{key:?}");
    }
}

/// Otherwise Ctrl would leave the page before the C that follows it.
#[test]
fn a_modifier_alone_takes_nothing_from_the_page() {
    assert!(stays(VK_CONTROL, CTRL));
    assert!(stays(VK_MENU, ALT));
    assert!(stays(VK_SHIFT, NONE));
}

#[test]
fn the_browser_gets_the_page_that_was_loaded_last() {
    let pages = Pages::default();
    let first = pages.put("<p>pierwszy</p>");
    assert_eq!(ask(&pages, &first).body().as_ref(), b"<p>pierwszy</p>");

    let second = pages.put("<p>drugi</p>");
    assert_ne!(
        first, second,
        "the same address would keep the place read up to"
    );
    let answer = ask(&pages, &second);
    assert_eq!(answer.status(), 200);
    assert_eq!(answer.headers()["content-type"], "text/html; charset=utf-8");
    assert_eq!(answer.headers()["referrer-policy"], "no-referrer");
    assert_eq!(answer.body().as_ref(), b"<p>drugi</p>");
    assert_eq!(ask(&pages, &first).status(), 404, "a mail that is closed");
    // Browsers ask for it by themselves
    let icon = ask(&pages, "http://thread-page.localhost/favicon.ico");
    assert_eq!((icon.status().as_u16(), icon.body().len()), (404, 0));
}

#[test]
fn a_page_can_be_larger_than_the_text_the_browser_takes() {
    let pages = Pages::default();
    let page = "ż".repeat(3 * 1024 * 1024);
    let address = pages.put(&page);
    assert_eq!(ask(&pages, &address).body().len(), page.len());
}

#[test]
fn an_address_in_a_mail_does_not_look_like_a_page() {
    let pages = Pages::default();
    assert!(is_own_page(&pages.put("")));
    for link in [
        "https://example.com/",
        "http://thread-page.localhost.example.com/1",
        "mailto:anna@example.com",
        "about:blank",
    ] {
        assert!(!is_own_page(link), "{link}");
    }
}
