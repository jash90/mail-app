//! Fingers on a phone.

mod support;

use egui::accesskit::Role;
use egui::{Event, Pos2, TouchDeviceId, TouchId, TouchPhase, pos2, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use support::*;

const SUBJECT: &str = "Oferta na nową stronę";

fn phone() -> (Window, Outside) {
    setup(PHONE)
        .configure(|builder| builder.with_step_dt(1.0 / 60.0).with_max_steps(300))
        .open()
}

/// The events that winit makes of a touch.
fn events(phase: TouchPhase, pos: Pos2) -> Vec<Event> {
    let mut events = vec![Event::Touch {
        device_id: TouchDeviceId(1),
        id: TouchId(1),
        phase,
        pos,
        force: None,
    }];
    match phase {
        TouchPhase::Start => events.extend([Event::PointerMoved(pos), button(pos, true)]),
        TouchPhase::Move => events.push(Event::PointerMoved(pos)),
        TouchPhase::End => events.extend([button(pos, false), Event::PointerGone]),
        TouchPhase::Cancel => events.push(Event::PointerGone),
    }
    events
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// One frame.
fn touch(window: &mut Window, phase: TouchPhase, pos: Pos2) {
    window.input_mut().events.extend(events(phase, pos));
    window.step();
}

fn tap(window: &mut Window, at: Pos2) {
    touch(window, TouchPhase::Start, at);
    window.run_steps(3);
    touch(window, TouchPhase::End, at);
}

/// Draws a finger up by this many points, in twelve frames.
fn swipe(window: &mut Window, from: Pos2, up: f32) {
    touch(window, TouchPhase::Start, from);
    for step in 1..=12u8 {
        let to = from - vec2(0.0, up * f32::from(step) / 12.0);
        touch(window, TouchPhase::Move, to);
    }
    touch(window, TouchPhase::End, from - vec2(0.0, up));
}

fn is_open(window: &Window) -> bool {
    window.query_by_label("Close").is_some()
}

#[test]
fn even_the_first_drag_scrolls_and_opens_nothing() {
    let (mut window, _) = phone();
    let before = line(&window, SUBJECT).rect();
    swipe(&mut window, before.center(), 200.0);
    let after = line(&window, SUBJECT).rect();
    assert!((before.top() - after.top()) >= 195.0, "{before} {after}");
    window.run();
    assert!(!is_open(&window));
    // It ran on after the finger was gone
    let end = line(&window, SUBJECT).rect();
    assert!(end.top() < after.top() - 20.0, "{after} {end}");
}

#[test]
fn a_tap_opens_and_leaves_no_highlight() {
    let (mut window, _) = phone();
    let shapes = window.output().shapes.len();
    let at = line(&window, SUBJECT).rect().center();
    touch(&mut window, TouchPhase::Start, at);
    window.run_steps(3);
    assert_eq!(window.output().shapes.len(), shapes);
    touch(&mut window, TouchPhase::End, at);
    window.run();
    assert!(is_open(&window));
}

#[test]
fn a_tap_on_a_moving_list_only_stops_it() {
    let (mut window, _) = phone();
    swipe(&mut window, pos2(200.0, 700.0), 300.0);
    window.run_steps(2);
    let at = line(&window, "Energia Przykładowa").rect().center();
    touch(&mut window, TouchPhase::Start, at);
    let stopped = list_place(&window);
    window.run_steps(3);
    touch(&mut window, TouchPhase::End, at);
    window.run();
    assert_eq!(list_place(&window), stopped);
    assert!(!is_open(&window));

    tap(&mut window, at);
    window.run();
    assert!(is_open(&window), "the next one opens");
}

/// Where some line of the list is, which tells how far it is scrolled.
fn list_place(window: &Window) -> (String, f32) {
    let first = &list(window)[3];
    let first = first.trim_start_matches("# ").to_owned();
    let top = window.get_by_label(&first).rect().top();
    (first, top)
}

#[test]
fn a_list_that_was_left_moving_stands_still_when_it_is_back() {
    let (mut window, _) = phone();
    swipe(&mut window, pos2(200.0, 700.0), 300.0);
    let tab = |window: &Window, name| {
        let tab = window.get_by_role_and_label(Role::Tab, name);
        tab.rect().center()
    };
    let summary = tab(&window, "Summary");
    tap(&mut window, summary);
    window.run_steps(2);
    let inbox = tab(&window, "Inbox");
    tap(&mut window, inbox);
    window.step();
    let place = list_place(&window);
    window.run();
    assert_eq!(list_place(&window), place);
}

/// A browser tells of a press first and only then that it was a touch, and it
/// tells of the end twice.
#[test]
fn the_first_drag_scrolls_in_a_browser_too() {
    let (mut window, _) = phone();
    let before = line(&window, SUBJECT).rect();
    let at = before.center();
    window.input_mut().events.push(button(at, true));
    window.step();
    window.input_mut().events.push(button(at, true));
    touch(&mut window, TouchPhase::Start, at);
    for step in 1..=12u8 {
        touch(
            &mut window,
            TouchPhase::Move,
            at - vec2(0.0, 15.0 * f32::from(step)),
        );
    }
    let end = at - vec2(0.0, 180.0);
    window.input_mut().events.push(button(end, false));
    window.step();
    touch(&mut window, TouchPhase::End, end);
    let after = line(&window, SUBJECT).rect();
    assert!(before.top() - after.top() >= 175.0, "{before} {after}");
    window.run();
    assert!(!is_open(&window));
}

#[test]
fn a_list_runs_on_when_the_last_move_and_the_end_come_together() {
    let (mut window, _) = phone();
    let from = line(&window, SUBJECT).rect().center();
    touch(&mut window, TouchPhase::Start, from);
    for step in 1..=9u8 {
        let to = from - vec2(0.0, 20.0 * f32::from(step));
        touch(&mut window, TouchPhase::Move, to);
    }
    let end = from - vec2(0.0, 200.0);
    let last = [TouchPhase::Move, TouchPhase::End].map(|phase| events(phase, end));
    window.input_mut().events.extend(last.concat());
    window.step();
    let released = list_place(&window);
    window.run();
    assert_ne!(list_place(&window), released);
}

#[test]
fn a_mouse_does_not_drag_the_list() {
    let (mut window, _) = phone();
    let before = line(&window, SUBJECT).rect();
    for has_touched in [false, true] {
        if has_touched {
            tap(&mut window, pos2(200.0, 60.0));
        }
        window.hover_at(before.center());
        window.drag_at(before.center());
        for step in 1..=12u8 {
            window.hover_at(before.center() - vec2(0.0, 15.0 * f32::from(step)));
        }
        window.drop_at(before.center() - vec2(0.0, 180.0));
        window.run();
        assert_eq!(line(&window, SUBJECT).rect(), before, "{has_touched}");
        assert!(!is_open(&window));
    }
}

#[test]
fn the_edge_of_the_list_is_no_scroll_bar_for_a_finger() {
    let (mut window, _) = phone();
    // A finger has to be known, as after the first touch of anything
    tap(&mut window, pos2(200.0, 60.0));
    window.run();
    let before = list_place(&window);
    tap(&mut window, pos2(PHONE[0] - 3.0, 500.0));
    window.run();
    assert!(is_open(&window), "the tap was for the line");
    let close = window.get_by_label("Close").rect().center();
    tap(&mut window, close);
    window.run();
    assert_eq!(list_place(&window), before);
}

#[test]
fn everything_to_press_is_large_enough_for_a_finger() {
    use mail_app_core::Event as ModelEvent;
    let check = |window: &Window, at_least: usize| {
        let nodes = window.query_all_by(|node| {
            let pressable = [Role::Button, Role::Tab];
            pressable.contains(&node.role())
        });
        let mut count = 0;
        for node in nodes {
            let size = node.rect().size();
            let name = name(&node.accesskit_node());
            assert!(size.min_elem() >= 44.0, "{name}: {size}");
            count += 1;
        }
        assert!(count >= at_least, "{count}");
    };
    let (mut window, outside) = setup(PHONE).open();
    check(&window, 10);
    open(&mut window, SUBJECT);
    check(&window, 1);
    press(&mut window, "Close");

    outside.report(ModelEvent::ModelChecked { installed: false });
    window.run();
    select_tab(&mut window, "Summary");
    check(&window, 3);
    window.get_by_label_contains("Pobierz").click();
    window.run();
    window.get_by_label("Anuluj");
    check(&window, 4);
    outside.report(ModelEvent::DownloadFinished(Ok(())));
    window.run_steps(3);
    outside.take_effects();
    outside.report(ModelEvent::SummaryFinished {
        job: 1,
        result: Err("Brak pamięci".into()),
    });
    window.run_steps(3);
    window.get_by_label("Retry");
    window.get_by_label("Refresh");
    check(&window, 4);
}
