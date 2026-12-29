//! Keyboard and mouse on the desktop.

mod support;

use egui::accesskit::Role;
use egui::{Color32, CursorIcon, Key, Modifiers, Shape};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use mail_app_core::{Effect, Event};
use support::*;

/// The name of the control that has the keyboard.
fn focused(window: &Window) -> Option<String> {
    let mut nodes = window.query_all_by(|node| node.is_focused() && node.role() != Role::Window);
    nodes.next().map(|node| name(&node.accesskit_node()))
}

fn tab(window: &mut Window) -> String {
    window.key_press(Key::Tab);
    window.run_steps(3);
    focused(window).expect("Tab always finds a control")
}

/// The names of all controls that Tab reaches, until it comes back to the first.
fn walk(window: &mut Window) -> Vec<String> {
    let mut names = vec![tab(window)];
    loop {
        let next = tab(window);
        if names.contains(&next) {
            assert_eq!(next, names[0], "in a circle");
            return names;
        }
        names.push(next);
    }
}

#[test]
fn tab_walks_through_the_tabs_and_the_whole_list() {
    let (mut window, _) = setup(DESKTOP).open();
    let names = walk(&mut window);
    assert_eq!(names[..2], ["Inbox", "Summary"]);
    // 33 mails, two of them in one line
    assert_eq!(names.len(), 2 + 32);
    assert!(names.last().unwrap().contains("Faktura VAT nr FT/0097"));
}

#[test]
fn a_line_that_gets_the_keyboard_comes_into_sight() {
    let (mut window, _) = setup([393.0, 480.0]).open();
    for _ in 0..34 {
        tab(&mut window);
        let node = window.query_by(|node| node.is_focused() && node.role() == Role::Button);
        if let Some(line) = node {
            let rect = line.rect();
            assert!(rect.top() >= 116.0 - 0.1, "{rect:?}");
            assert!(rect.bottom() <= 480.0 - 49.0 + 0.1, "{rect:?}");
        }
    }

    // And back again
    for _ in 0..10 {
        window.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        window.run_steps(4);
        let line = window.get_by(|node| node.is_focused() && node.role() == Role::Button);
        assert!(line.rect().top() >= 116.0 - 0.1);
    }
}

#[test]
fn enter_opens_a_mail_and_escape_goes_back_to_its_line() {
    for size in [PHONE, DESKTOP] {
        let (mut window, _) = setup(size).open();
        for _ in 0..4 {
            tab(&mut window);
        }
        let line = focused(&window).unwrap();
        assert!(line.contains("Code review"));
        window.key_press(Key::Enter);
        window.run();
        window.get_by_role_and_label(Role::Heading, "Code review: moduł płatności");

        window.key_press(Key::Escape);
        window.run();
        assert!(window.query_by_label("Close").is_none());
        assert_eq!(focused(&window), Some(line));
    }
}

#[test]
fn space_opens_a_bundle_and_the_arrows_move_along_the_list() {
    let (mut window, _) = setup(TALL_PHONE).open();
    line(&window, "Kurier Przykładowy, 2,").focus();
    window.run();
    window.key_press(Key::Space);
    window.run();
    window.key_press(Key::ArrowDown);
    window.run();
    let nested = "Kurier Przykładowy, Paczka czeka w automacie paczkowym, 14:03";
    assert_eq!(focused(&window).as_deref(), Some(nested));
}

#[test]
fn the_close_button_can_be_reached() {
    let (mut window, _) = setup(PHONE).open();
    open(&mut window, "Code review");
    assert_eq!(tab(&mut window), "Close");
    window.key_press(Key::Enter);
    window.run();
    assert!(window.query_by_label("Close").is_none());
    line(&window, "Code review");
}

#[test]
fn every_control_of_the_summary_tab_can_be_reached() {
    let (mut window, outside) = setup(PHONE).open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    select_tab(&mut window, "Summary");
    let job = outside.take_job();
    let result = Err("Brak pamięci".to_owned());
    outside.report(Event::SummaryFinished { job, result });
    window.run_steps(3);
    outside.take_effects();
    let names = walk(&mut window);
    let model = "Qwen 3.5 0.8B (Alibaba), 533 MB, ● Aktywny";
    assert_eq!(names, ["Inbox", "Summary", "Refresh", "Retry", model]);
}

#[test]
fn escape_closes_the_question_before_the_thread() {
    let (mut window, outside) = setup(DESKTOP).with_mailbox(read_mailbox()).open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    open(&mut window, "Code review");
    select_tab(&mut window, "Summary");
    window.run();

    // The keyboard has its own way to delete
    window.get_by_label_contains("● Aktywny").focus();
    window.run();
    window.key_press(Key::Delete);
    window.run();
    window.get_by_role_and_label(Role::Dialog, "Usuń model");
    assert_eq!(tab(&mut window), "Anuluj");
    assert_eq!(tab(&mut window), "Usuń");
    assert_eq!(tab(&mut window), "Anuluj", "nothing behind it");

    window.key_press(Key::Escape);
    window.run();
    assert!(window.query_by_role(Role::Dialog).is_none());
    window.get_by_label("Close");

    window.key_press(Key::Escape);
    window.run();
    assert!(window.query_by_label("Close").is_none());
    let taken = outside.take_effects();
    assert!(!taken.contains(&Effect::DeleteModel), "{taken:?}");
}

/// The demo mailbox without unread mail.
fn read_mailbox() -> mail_app_core::Mailbox {
    let mut mailbox = mail_app_core::demo_mailbox(&clock());
    for thread in &mut mailbox.threads {
        thread.is_read = true;
    }
    mailbox
}

/// The rings around the control with the keyboard: rectangles with a line of
/// two points and no colour of their own.
fn rings(window: &Window) -> Vec<egui::Rect> {
    let shapes = window.output().shapes.iter();
    shapes
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.stroke.width == 2.0 && rect.fill == Color32::TRANSPARENT => {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_control_with_the_keyboard_has_a_ring_and_a_clicked_one_has_none() {
    let (mut window, _) = setup(DESKTOP).open();
    assert_eq!(rings(&window).len(), 0);
    for _ in 0..5 {
        tab(&mut window);
        let node = window.get_by(|node| node.is_focused() && node.role() != Role::Window);
        let [ring] = rings(&window)[..] else {
            panic!("one ring expected");
        };
        assert!(node.rect().expand(4.0).contains_rect(ring), "{ring:?}");
    }
    let (mut window, _) = setup(DESKTOP).open();
    open(&mut window, "Code review");
    assert_eq!(rings(&window).len(), 0);
}

#[test]
fn the_pointer_is_a_hand_over_a_line_and_the_line_lights_up() {
    let (mut window, _) = setup(DESKTOP).open();
    let row = line(&window, "Code review").rect();
    let lit = |window: &Window| {
        let shapes = window.output().shapes.iter();
        let fills = shapes.filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.rect == row => Some(rect.fill),
            _ => None,
        });
        fills.collect::<Vec<_>>().pop()
    };
    let cursor = |window: &Window| window.output().platform_output.cursor_icon;
    assert_eq!((lit(&window), cursor(&window)), (None, CursorIcon::Default));

    window.hover_at(row.center());
    window.run();
    let light = lit(&window).expect("a background");
    assert_ne!(
        light,
        Color32::from_rgb(0x18, 0x18, 0x1b),
        "that is the open one"
    );
    assert_eq!(cursor(&window), CursorIcon::PointingHand);
    // Also while the button is down
    window.drag_at(row.center());
    window.step();
    assert_eq!(
        (lit(&window), cursor(&window)),
        (Some(light), CursorIcon::PointingHand)
    );
    window.drop_at(row.center());
    window.run();
    window.get_by_label("Close");

    // Nothing to press in a day heading
    let day = window.get_by_role_and_label(Role::Heading, "Today").rect();
    window.hover_at(day.center());
    window.run();
    assert_eq!(cursor(&window), CursorIcon::Default);
}

#[test]
fn the_card_gets_the_keyboard_back_after_the_question() {
    let (mut window, outside) = setup(PHONE).with_mailbox(read_mailbox()).open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    select_tab(&mut window, "Summary");
    window.run();
    for key in [Key::Escape, Key::Enter] {
        window.get_by_label_contains("● Aktywny").focus();
        window.run();
        window.key_press(Key::Backspace);
        window.run();
        assert_eq!(tab(&mut window), "Anuluj");
        window.key_press(key);
        window.run();
        assert!(window.query_by_role(Role::Dialog).is_none());
        assert!(focused(&window).unwrap().contains("● Aktywny"), "{key:?}");
    }
}
