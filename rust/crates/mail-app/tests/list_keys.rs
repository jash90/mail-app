//! The list of mail with the keyboard alone, in windows that are shorter than
//! the list.

mod support;

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use mail_app_core::Mailbox;
use support::*;

const SHORT: [f32; 2] = [393.0, 480.0];
/// Where the list begins and ends in that window.
const TOP: f32 = 116.0;
const BOTTOM: f32 = SHORT[1] - 49.0;

fn short_window() -> Window {
    setup(SHORT).open().0
}

/// The line with the keyboard, which has to be in sight.
fn line_in_sight(window: &Window) -> String {
    let node = window.get_by(|node| node.is_focused() && node.role() == Role::Button);
    let rect = node.rect();
    assert!(rect.top() >= TOP - 0.1, "{rect}");
    assert!(rect.bottom() <= BOTTOM + 0.1, "{rect}");
    name(&node.accesskit_node())
}

/// Where the first day begins. Its text stands 16 points lower.
fn list_top(window: &Window) -> f32 {
    let heading = window.get_by_role_and_label(Role::Heading, "Today");
    heading.rect().top() - 16.0
}

#[test]
fn the_arrows_walk_the_whole_list_and_it_follows() {
    for size in [SHORT, [1100.0, 480.0]] {
        let (mut window, _) = setup(size).open();
        let lines = demo_lines();
        for line in &lines {
            key(&mut window, Key::ArrowDown);
            assert_eq!(line_in_sight(&window), *line);
        }
        key(&mut window, Key::ArrowDown);
        assert_eq!(line_in_sight(&window), lines[31], "it ends there");

        for line in lines.iter().rev().skip(1) {
            key(&mut window, Key::ArrowUp);
            assert_eq!(line_in_sight(&window), *line);
        }
        key(&mut window, Key::ArrowUp);
        assert_eq!(line_in_sight(&window), lines[0]);
        assert_eq!(list_top(&window), TOP, "with its day");
    }
}

#[test]
fn page_down_misses_no_line_and_ends_at_the_last() {
    let mut window = short_window();
    let lines = demo_lines();
    let mut seen = std::collections::HashSet::new();
    let mut at = 0;
    for _ in 0..lines.len() {
        key(&mut window, Key::PageDown);
        let line = line_in_sight(&window);
        for name in list(&window) {
            let is_whole = |rect: egui::Rect| rect.top() >= TOP && rect.bottom() <= BOTTOM;
            if window
                .query_by_label(&name)
                .is_some_and(|it| is_whole(it.rect()))
            {
                seen.insert(name);
            }
        }
        let next = lines.iter().position(|it| *it == line).unwrap();
        assert!(next > at || next == lines.len() - 1, "{line}");
        at = next;
        if at == lines.len() - 1 {
            break;
        }
    }
    assert_eq!(at, lines.len() - 1);
    assert_eq!(seen.len(), lines.len(), "every line was in sight");

    let mut pages = 0;
    while at > 0 {
        key(&mut window, Key::PageUp);
        let line = line_in_sight(&window);
        at = lines.iter().position(|it| *it == line).unwrap();
        pages += 1;
    }
    assert!((5..15).contains(&pages), "{pages}");
    assert_eq!(list_top(&window), TOP);
}

#[test]
fn home_and_end_lead_to_the_ends_of_the_list() {
    let mut window = short_window();
    let lines = demo_lines();
    key(&mut window, Key::End);
    assert_eq!(line_in_sight(&window), lines[31]);
    let last = line(&window, "Faktura VAT nr FT/0097").rect();
    assert_eq!(last.bottom(), BOTTOM - 16.0, "with the space below it");
    key(&mut window, Key::Home);
    assert_eq!(line_in_sight(&window), lines[0]);
    assert_eq!(list_top(&window), TOP);
}

/// egui has arrows of its own, which must not move the keyboard once more.
#[test]
fn every_press_counts_once() {
    let lines = demo_lines();
    let mut window = short_window();
    key(&mut window, Key::ArrowDown);

    // In frames that follow each other
    for _ in 0..3 {
        window.key_press(Key::ArrowDown);
    }
    window.run();
    assert_eq!(line_in_sight(&window), lines[3]);

    // Together, when a frame was late
    let press = Event::Key {
        key: Key::ArrowDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let presses = [press.clone(), press.clone(), press];
    window.input_mut().events.extend(presses);
    window.step();
    window.run();
    assert_eq!(line_in_sight(&window), lines[6]);
}

#[test]
fn a_line_that_the_wheel_moves_away_keeps_the_keyboard() {
    let lines = demo_lines();
    let mut window = short_window();
    for _ in 0..2 {
        key(&mut window, Key::ArrowDown);
    }
    let shapes = window.output().shapes.len();
    scroll(&mut window, 1500.0);
    assert_eq!(focused(&window).as_ref(), Some(&lines[1]));
    assert!(find_line(&window, "Code review").unwrap().rect().bottom() < 0.0);
    assert!(window.output().shapes.len() < shapes + 20);
    key(&mut window, Key::ArrowDown);
    assert_eq!(line_in_sight(&window), lines[2]);

    // Also when the key leads to where it is already
    key(&mut window, Key::Home);
    scroll(&mut window, 1500.0);
    key(&mut window, Key::Home);
    assert_eq!(line_in_sight(&window), lines[0]);
}

/// It would lead to a line, and the next one would open it.
#[test]
fn the_space_bar_does_not_turn_pages_of_the_list() {
    let mut window = short_window();
    let before = list(&window);
    key(&mut window, Key::Space);
    assert_eq!(focused(&window), None);
    assert_eq!(list(&window), before);
}

#[test]
fn tab_leads_to_one_line_of_the_list_and_past_it() {
    let lines = demo_lines();
    let (mut window, _) = setup(DESKTOP).without_web_view().open();
    let tab = |window: &mut Window| {
        key(window, Key::Tab);
        focused(window).expect("a control")
    };
    let first = [(); 4].map(|()| tab(&mut window));
    assert_eq!(first, ["Inbox", "Summary", &lines[0], "Inbox"]);

    // The line that was in use, in both directions
    tab(&mut window);
    tab(&mut window);
    for _ in 0..4 {
        key(&mut window, Key::ArrowDown);
    }
    assert_eq!(tab(&mut window), "Inbox");
    for expected in [&lines[4], "Summary"] {
        window.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        window.run();
        assert_eq!(focused(&window).as_deref(), Some(expected));
    }
    assert_eq!(tab(&mut window), lines[4]);

    // An open mail comes after it
    key(&mut window, Key::Enter);
    line(&window, "Zdjęcia z Mazur").focus();
    window.run();
    assert_eq!(tab(&mut window), "Close");
    assert_eq!(tab(&mut window), "Messages");
    assert_eq!(tab(&mut window), "Inbox");
}

#[test]
fn tab_leads_to_the_line_that_was_clicked_or_else_to_the_first_in_sight() {
    let mut window = short_window();
    scroll(&mut window, 1000.0);
    let before = list(&window);
    for _ in 0..3 {
        key(&mut window, Key::Tab);
    }
    line_in_sight(&window);
    assert_eq!(list(&window), before, "nothing moved");

    let (mut window, _) = setup(DESKTOP).open();
    open(&mut window, "Zdjęcia z Mazur");
    for _ in 0..3 {
        key(&mut window, Key::Tab);
    }
    assert!(focused(&window).unwrap().contains("Zdjęcia z Mazur"));
    key(&mut window, Key::ArrowDown);
    assert!(focused(&window).unwrap().contains("Nowe zasady logowania"));
}

#[test]
fn the_arrows_lead_from_the_tabs_into_the_list() {
    let lines = demo_lines();
    for arrow in [Key::ArrowUp, Key::ArrowDown] {
        let mut window = short_window();
        key(&mut window, Key::Tab);
        assert_eq!(focused(&window).as_deref(), Some("Inbox"));
        key(&mut window, Key::ArrowRight);
        assert_eq!(focused(&window).as_deref(), Some("Summary"));
        key(&mut window, arrow);
        assert_eq!(line_in_sight(&window), lines[0]);
    }
}

#[test]
fn a_screen_reader_gives_any_line_the_keyboard() {
    let lines = demo_lines();
    let mut window = short_window();
    let node = line(&window, "Zdjęcia z Mazur");
    let supports_focus = node
        .accesskit_node()
        .data()
        .supports_action(egui::accesskit::Action::Focus);
    assert!(supports_focus);
    node.focus();
    window.run();
    assert_eq!(line_in_sight(&window), lines[3]);
    key(&mut window, Key::ArrowDown);
    assert_eq!(line_in_sight(&window), lines[4]);
}

#[test]
fn a_bundle_opens_and_the_arrows_go_through_it() {
    let mut window = short_window();
    let bundle = "Kurier Przykładowy, 2,";
    scroll_to(&mut window, bundle);
    line(&window, bundle).focus();
    window.run();
    key(&mut window, Key::Space);
    let nested = [
        "Kurier Przykładowy, Paczka czeka w automacie paczkowym, 14:03",
        "Kurier Przykładowy, Kurier dostarczy dziś Twoją paczkę, 07:20",
    ];
    for expected in nested {
        key(&mut window, Key::ArrowDown);
        assert_eq!(line_in_sight(&window), expected);
    }
    key(&mut window, Key::ArrowDown);
    assert!(line_in_sight(&window).contains("Tydzień w technologii"));
}

#[test]
fn an_empty_list_takes_no_key_amiss() {
    let (mut window, _) = setup(SHORT).with_mailbox(Mailbox::default()).open();
    for pressed in [
        Key::ArrowDown,
        Key::PageDown,
        Key::End,
        Key::Home,
        Key::ArrowUp,
    ] {
        key(&mut window, pressed);
    }
    assert_eq!(focused(&window), None);
}
