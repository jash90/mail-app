//! Reading a mail and the summaries with the keyboard alone.

mod support;

use egui::accesskit::Role;
use egui::{Color32, FocusDirection, Key, Modifiers, Rect, Shape};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use mail_app_core::{Effect, Event};
use support::*;

/// What Tab finds after the Close button.
const MAIL: Option<&str> = Some("Messages");
const SHORT: [f32; 2] = [393.0, 480.0];
const SHORT_AND_WIDE: [f32; 2] = [1100.0, 480.0];

/// Opens the second mail of the list from the keyboard.
fn open_with_enter(window: &mut Window) {
    for pressed in [Key::ArrowDown, Key::ArrowDown, Key::Enter] {
        key(window, pressed);
    }
    window.get_by_role_and_label(Role::Heading, "Code review: moduł płatności");
}

#[test]
fn a_mail_opened_with_enter_gets_the_keyboard_and_escape_goes_back_to_its_line() {
    for size in [PHONE, DESKTOP] {
        let (mut window, outside) = setup(size).open();
        open_with_enter(&mut window);
        let calls = outside.take_calls();
        let [Call::Load(_), Call::Place(area), Call::Focus] = calls[..] else {
            panic!("{calls:?}");
        };
        assert_eq!(focused(&window).as_deref(), MAIL);
        assert_eq!(rings(&window).len(), 0, "the line has lost it");
        // The page covers its place, so a line above it tells who has the keyboard
        let mark = Rect::from_min_max(area.rect.min - egui::vec2(0.0, 2.0), area.rect.right_top());
        assert!(accents(&window).contains(&mark));

        key(&mut window, Key::Escape);
        assert_eq!(
            outside.take_calls(),
            [Call::Hide, Call::Load(String::new())]
        );
        assert!(focused(&window).unwrap().contains("Code review"));
        assert_eq!(rings(&window).len(), 1);
        key(&mut window, Key::ArrowDown);
        assert!(focused(&window).unwrap().contains("Sklep Przykładowy"));
    }
}

/// On Windows the page is a window of its own, and that of egui loses the
/// keyboard to it.
#[test]
fn a_page_keeps_the_keyboard_that_the_window_lost_to_it() {
    let (mut window, outside) = setup(DESKTOP).open();
    open_with_enter(&mut window);
    assert_eq!(outside.take_calls().last(), Some(&Call::Focus));
    let marks = accents(&window);
    // The second time the user comes back from another program
    for is_focused in [false, true] {
        window.input_mut().focused = is_focused;
        window.event(egui::Event::WindowFocused(is_focused));
        window.run();
        assert_eq!(outside.take_calls(), [], "{is_focused}");
        assert_eq!(accents(&window), marks);
    }
    key(&mut window, Key::ArrowDown);
    assert_eq!(outside.take_calls(), [Call::Focus, Call::RepeatKey]);
}

/// The rectangles in the colour of the ring.
fn accents(window: &Window) -> Vec<Rect> {
    let shapes = window.output().shapes.iter();
    let fills = shapes.filter_map(|clipped| match &clipped.shape {
        Shape::Rect(rect) if rect.fill == Color32::from_rgb(0x81, 0x8c, 0xf8) => Some(rect.rect),
        _ => None,
    });
    fills.collect()
}

#[test]
fn tab_leads_from_the_close_button_into_the_page_and_out_again() {
    use FocusDirection::{Next, Previous};
    for (size, after) in [(PHONE, "Close"), (DESKTOP, "Inbox")] {
        let (mut window, outside) = setup(size).open();
        open(&mut window, "Code review");
        assert!(
            !outside.take_calls().contains(&Call::Focus),
            "opened with the mouse"
        );
        for (direction, expected) in [(Next, after), (Previous, "Close")] {
            window.get_by_label("Close").focus();
            window.run();
            assert_eq!(outside.take_calls(), []);
            key(&mut window, Key::Tab);
            assert_eq!(outside.take_calls(), [Call::Focus]);
            assert_eq!(focused(&window).as_deref(), MAIL);
            window.run_steps(3);
            assert_eq!(outside.take_calls(), [], "once is enough");

            outside.leave_page(direction);
            window.run();
            assert_eq!(focused(&window).as_deref(), Some(expected));
            assert_eq!(outside.take_calls(), [], "it does not go back at once");
        }
    }
}

/// In a browser and on Windows the page takes the keyboard away from the whole
/// window of egui.
#[test]
fn a_page_with_the_keyboard_is_marked_and_left_alone_while_egui_has_none() {
    let (mut window, outside) = setup(DESKTOP).open();
    open(&mut window, "Code review");
    window.get_by_label("Close").focus();
    window.run();
    key(&mut window, Key::Tab);
    let marks = accents(&window);
    assert_eq!(outside.take_calls().last(), Some(&Call::Focus));
    for has_focus in [false, true] {
        window.input_mut().focused = has_focus;
        window.event(egui::Event::WindowFocused(has_focus));
        window.run_steps(3);
        assert_eq!(outside.take_calls(), [], "it stays where the user has it");
        assert_eq!(accents(&window), marks);
    }
}

/// The page would keep the keys that are meant for the control.
#[test]
fn a_screen_reader_takes_the_keyboard_out_of_the_page() {
    let (mut window, outside) = setup(DESKTOP).open();
    open_with_enter(&mut window);
    outside.take_calls();
    window.get_by_label("Close").focus();
    window.run();
    assert_eq!(outside.take_calls(), [Call::Unfocus]);
    assert_eq!(focused(&window).as_deref(), Some("Close"));
    line(&window, "Code review").focus();
    window.run();
    assert_eq!(outside.take_calls(), [], "the page has it no more");

    // A press beside the page takes it by itself
    window.get_by_label("Close").focus();
    window.run();
    key(&mut window, Key::Tab);
    assert_eq!(outside.take_calls(), [Call::Focus]);
    window.hover_at(egui::pos2(700.0, 40.0));
    window.drag_at(egui::pos2(700.0, 40.0));
    window.drop_at(egui::pos2(700.0, 40.0));
    window.run();
    assert_eq!(outside.take_calls(), []);
    assert_eq!(focused(&window), None);
}

/// A click into the page gives it the keyboard, and egui hears nothing of it.
#[test]
fn a_page_that_got_the_keyboard_from_a_click_lets_it_go() {
    for direction in [FocusDirection::Next, FocusDirection::Previous] {
        let (mut window, outside) = setup(PHONE).open();
        open(&mut window, "Code review");
        outside.take_calls();
        outside.leave_page(direction);
        window.run();
        assert_eq!(focused(&window).as_deref(), Some("Close"));
        assert_eq!(outside.take_calls(), []);
    }
}

#[test]
fn keys_that_scroll_lead_into_an_open_mail() {
    let keys = [Key::PageDown, Key::Space, Key::End, Key::ArrowDown];
    // The page gets that key as well, or the user would have to press it twice
    let scrolled = [Call::Focus, Call::RepeatKey];
    for (size, keys) in [(PHONE, &keys[..]), (DESKTOP, &keys[..1])] {
        for &pressed in keys {
            let (mut window, outside) = setup(size).open();
            open(&mut window, "Code review");
            outside.take_calls();
            key(&mut window, pressed);
            assert_eq!(outside.take_calls(), scrolled, "{pressed:?}");
            // The platform may have kept the keyboard for egui after a key
            // that was none for the page
            key(&mut window, pressed);
            assert_eq!(outside.take_calls(), scrolled, "{pressed:?}");
        }
    }

    // Beside the mail they belong to the list, and to a button what it takes
    let (mut window, outside) = setup(DESKTOP).open();
    open(&mut window, "Code review");
    outside.take_calls();
    line(&window, "Code review").focus();
    window.run();
    key(&mut window, Key::ArrowDown);
    assert!(focused(&window).unwrap().contains("Sklep Przykładowy"));
    window.get_by_label("Close").focus();
    window.run();
    assert_eq!(outside.take_calls(), []);
    key(&mut window, Key::PageDown);
    assert_eq!(outside.take_calls(), scrolled);
    window.get_by_label("Close").focus();
    window.run();
    key(&mut window, Key::Space);
    assert!(window.query_by_label("Close").is_none());
}

/// Opens the longest mail of the demo, which shows as text.
fn open_text(size: [f32; 2]) -> Window {
    let (mut window, _) = setup(size).without_web_view().open();
    let mail = "Oferta na nową stronę";
    scroll_to(&mut window, mail);
    line(&window, mail).focus();
    window.run();
    key(&mut window, Key::Enter);
    assert_eq!(focused(&window).as_deref(), MAIL);
    window
}

/// Where the first message begins.
fn text_top(window: &Window) -> f32 {
    let first = window.get_by_label_contains("wstępna oferta na nową stronę");
    first.rect().top()
}

/// The line below the last message.
fn is_end_in_sight(window: &Window) -> bool {
    let times = window.query_all_by_label_contains("ago");
    let bottoms = times.map(|it| it.rect().bottom());
    bottoms.fold(0.0, f32::max) <= SHORT[1] - 40.0
}

#[test]
fn a_mail_without_a_page_is_read_with_the_keys() {
    const VISIBLE: f32 = SHORT[1] - 88.0;
    for size in [SHORT, SHORT_AND_WIDE] {
        let mut window = open_text(size);
        let top = text_top(&window);
        assert!(!is_end_in_sight(&window), "it is longer than the window");
        assert_eq!(rings(&window).len(), 0);

        key(&mut window, Key::ArrowDown);
        assert_eq!(text_top(&window), top - 40.0);
        key(&mut window, Key::ArrowUp);
        assert_eq!(text_top(&window), top);

        // Whatever turns a page leaves a part of it in sight
        for (forth, back) in [
            (
                (Key::PageDown, Modifiers::NONE),
                (Key::PageUp, Modifiers::NONE),
            ),
            (
                (Key::Space, Modifiers::NONE),
                (Key::Space, Modifiers::SHIFT),
            ),
        ] {
            window.key_press_modifiers(forth.1, forth.0);
            window.run();
            let moved = top - text_top(&window);
            assert!(moved > VISIBLE / 2.0 && moved <= VISIBLE - 20.0, "{moved}");
            window.key_press_modifiers(back.1, back.0);
            window.run();
            assert_eq!(text_top(&window), top);
        }

        for _ in 0..10 {
            key(&mut window, Key::Space);
        }
        assert!(is_end_in_sight(&window));
        let end = text_top(&window);
        key(&mut window, Key::Home);
        assert_eq!(text_top(&window), top);
        key(&mut window, Key::End);
        assert_eq!(text_top(&window), end);

        key(&mut window, Key::Escape);
        assert!(window.query_by_label("Close").is_none());
        assert!(focused(&window).unwrap().contains("Oferta na nową"));
    }
}

#[test]
fn a_mail_opened_with_the_mouse_is_read_with_the_keys_as_well() {
    for size in [SHORT, SHORT_AND_WIDE] {
        let (mut window, _) = setup(size).without_web_view().open();
        scroll_to(&mut window, "Oferta na nową stronę");
        open(&mut window, "Oferta na nową stronę");
        let top = text_top(&window);
        key(&mut window, Key::PageDown);
        assert!(text_top(&window) < top - 100.0);
        assert_eq!(focused(&window), None);
    }
}

/// The Summary tab with nine summaries, or nine errors.
fn summaries(size: [f32; 2], result: Result<&str, &str>) -> Window {
    let (mut window, outside) = setup(size).open();
    finish_summaries(&mut window, &outside, result);
    window
}

/// Where the list of summaries is.
fn summary_list(size: [f32; 2]) -> Rect {
    let width = if size[0] > 840.0 { 396.0 } else { size[0] };
    Rect::from_min_max(egui::pos2(0.0, 64.0), egui::pos2(width, size[1] - 49.0))
}

const FIRST: &str = "Spotkanie zespołu przeniesione na czwartek 14:00";

#[test]
fn the_summaries_are_read_to_their_end_with_the_keys() {
    for size in [SHORT, SHORT_AND_WIDE] {
        let place = summary_list(size);
        let mut window = summaries(size, Ok(&"Zdanie numer jeden. ".repeat(8)));
        let first = window.get_by_label(FIRST).rect().top();
        let card = |window: &Window| window.get_by_label_contains("● Aktywny").rect();
        assert!(card(&window).top() > place.bottom());
        for (pressed, times) in [
            (Key::PageDown, 8),
            (Key::Space, 8),
            (Key::End, 1),
            (Key::ArrowDown, 60),
        ] {
            for _ in 0..times {
                key(&mut window, pressed);
            }
            assert!(place.contains_rect(card(&window)), "{pressed:?}");
            assert_eq!(focused(&window), None);
            key(&mut window, Key::Home);
            assert_eq!(window.get_by_label(FIRST).rect().top(), first);
        }
    }
}

/// The arrows would otherwise jump to the next button, which can be far away.
#[test]
fn the_arrows_scroll_the_summaries_whatever_has_the_keyboard() {
    let mut window = summaries(SHORT, Ok("Zdanie numer jeden."));
    for control in ["Refresh", "Summary"] {
        window.get_by_label(control).focus();
        window.run();
        let top = window.get_by_label(FIRST).rect().top();
        for (pressed, moved) in [(Key::ArrowDown, 40.0), (Key::ArrowUp, 0.0)] {
            key(&mut window, pressed);
            assert_eq!(window.get_by_label(FIRST).rect().top(), top - moved);
            assert_eq!(focused(&window).as_deref(), Some(control));
        }
    }
    // The other two still lead from tab to tab
    key(&mut window, Key::ArrowLeft);
    assert_eq!(focused(&window).as_deref(), Some("Inbox"));
}

#[test]
fn the_list_of_summaries_follows_the_keyboard() {
    for size in [SHORT, SHORT_AND_WIDE] {
        let mut window = summaries(size, Err("Brak pamięci"));
        let place = summary_list(size);
        let check = |window: &Window| {
            let node = window.get_by(|node| node.is_focused() && node.role() == Role::Button);
            let name = name(&node.accesskit_node());
            let [ring] = rings(window)[..] else {
                panic!("one ring");
            };
            let is_in_list = name != "Refresh";
            assert!(!is_in_list || place.contains_rect(ring), "{name}: {ring}");
            name
        };
        let mut names = Vec::new();
        for _ in 0..2 {
            key(&mut window, Key::Tab);
        }
        for _ in 0..11 {
            key(&mut window, Key::Tab);
            names.push(check(&window));
        }
        assert_eq!(names[0], "Refresh");
        assert!(names[1..10].iter().all(|it| it == "Retry"), "{names:?}");
        assert!(names[10].contains("● Aktywny"));
        for _ in 0..10 {
            window.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
            window.run();
            check(&window);
        }

        // The same control once more, after nothing had the keyboard
        for _ in 0..2 {
            window.get_by_label_contains("● Aktywny").focus();
            window.run();
            assert!(check(&window).contains("● Aktywny"));
            key(&mut window, Key::Home);
            window.hover_at(place.left_top());
            window.drag_at(place.left_top());
            window.drop_at(place.left_top());
            window.run();
            assert_eq!(focused(&window), None);
        }
    }
}

#[test]
fn behind_the_question_no_key_moves_anything() {
    let mut mailbox = read_mailbox();
    for thread in mailbox.threads.iter_mut().take(9) {
        thread.is_read = false;
    }
    let (mut window, outside) = setup(DESKTOP).with_mailbox(mailbox).open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    select_tab(&mut window, "Summary");
    while let [Effect::Summarize { job, .. }] = outside.take_effects()[..] {
        let result = Ok("Zdanie numer jeden. ".repeat(8));
        outside.report(Event::SummaryFinished { job, result });
        window.run_steps(3);
    }
    window.run();
    window.get_by_label_contains("● Aktywny").focus();
    window.run();
    let card = window.get_by_label_contains("● Aktywny").rect();
    key(&mut window, Key::Delete);
    window.get_by_role_and_label(Role::Dialog, "Usuń model");
    for pressed in [Key::PageUp, Key::Home, Key::ArrowUp, Key::Space] {
        key(&mut window, pressed);
        assert_eq!(window.get_by_label_contains("● Aktywny").rect(), card);
    }
    window.get_by_role_and_label(Role::Dialog, "Usuń model");
}
