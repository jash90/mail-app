//! Presses that last: a finger that rests before it pushes, and what holding means.
//! For the card of the model that is in `model_card`.

mod support;

use egui::accesskit::Role;
use egui::{Pos2, TouchPhase, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use support::finger::*;
use support::*;

#[test]
fn a_finger_that_rested_still_pushes_the_list() {
    for (rest, stops_it) in [(0.3, false), (1.0, false), (2.5, false), (1.0, true)] {
        let (mut window, _) = phone();
        let from = pos2(200.0, 700.0);
        if stops_it {
            swipe(&mut window, from, 300.0);
            window.run_steps(5);
        }
        touch(&mut window, TouchPhase::Start, from);
        window.run_steps((rest * 60.0) as usize);
        let mail = in_the_middle(&window);
        let top = |window: &Window| window.get_by_label(&mail).rect().top();
        let before = top(&window);
        for step in 1..=10u8 {
            let to = from - vec2(0.0, 20.0 * f32::from(step));
            touch(&mut window, TouchPhase::Move, to);
        }
        // egui draws it a frame later
        window.step();
        let moved = before - top(&window);
        assert!(moved >= 199.0, "{moved} after {rest} s");
        window.run_steps(6);
        touch(&mut window, TouchPhase::End, from - vec2(0.0, 200.0));
        window.run();
        assert!(!is_open(&window));
    }
}

/// The text can be selected, so it senses presses as the lines do.
#[test]
fn a_finger_that_rested_on_the_text_of_a_mail_pushes_it() {
    let (mut window, _) = setup([PHONE[0], 480.0])
        .without_web_view()
        .configure(|builder| builder.with_step_dt(1.0 / 60.0).with_max_steps(300))
        .open();
    scroll_to(&mut window, SUBJECT);
    let at = line(&window, SUBJECT).rect().center();
    tap(&mut window, at);
    window.run();
    let text = "wstępna oferta na nową stronę";
    let place = |window: &Window| window.get_by_label_contains(text).rect();
    let before = place(&window);
    let from = pos2(200.0, before.bottom() - 10.0);
    touch(&mut window, TouchPhase::Start, from);
    window.run_steps(90);
    for step in 1..=10u8 {
        let to = from - vec2(0.0, 10.0 * f32::from(step));
        touch(&mut window, TouchPhase::Move, to);
    }
    window.step();
    let moved = before.top() - place(&window).top();
    assert!(moved >= 99.0, "{moved}");
}

/// In the current app holding a mail asks what to do with it. Until that is
/// here it does nothing, and a finger may rest on the list while its owner reads.
#[test]
fn holding_a_mail_opens_nothing() {
    let (mut window, _) = phone();
    let at = line(&window, SUBJECT).rect().center();
    for (seconds, opens) in [(0.6, false), (2.0, false), (0.4, true)] {
        touch(&mut window, TouchPhase::Start, at);
        window.run_steps((seconds * 60.0) as usize);
        touch(&mut window, TouchPhase::End, at);
        window.run();
        assert_eq!(is_open(&window), opens, "{seconds} s");
    }
}

/// Nothing else has a meaning for holding, there or in the current app.
#[test]
fn a_slow_press_on_a_button_counts() {
    let (mut window, _) = phone();
    let press_slowly = |window: &mut Window, at: Pos2| {
        touch(window, TouchPhase::Start, at);
        window.run_steps(90);
        touch(window, TouchPhase::End, at);
        window.run_steps(4);
    };
    open(&mut window, SUBJECT);
    let close = window.get_by_label("Close").rect().center();
    press_slowly(&mut window, close);
    assert!(!is_open(&window));

    let tab = window.get_by_role_and_label(Role::Tab, "Summary").rect();
    press_slowly(&mut window, tab.center());
    window.get_by_role_and_label(Role::Heading, "AI Summary");

    // And a slow click opens a mail
    let tab = window.get_by_role_and_label(Role::Tab, "Inbox").rect();
    press_slowly(&mut window, tab.center());
    let at = line(&window, SUBJECT).rect().center();
    window.hover_at(at);
    window.drag_at(at);
    window.run_steps(90);
    window.drop_at(at);
    window.run();
    assert!(is_open(&window));
}
