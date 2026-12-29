//! Fingers on a phone that tap and push. Those that rest are in `holding`.

mod support;

use egui::accesskit::Role;
use egui::{Event, TouchPhase, pos2, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use support::finger::*;
use support::*;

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
    press(&mut window, "Close");

    // The keyboard and a screen reader stop nothing
    swipe(&mut window, pos2(200.0, 700.0), 300.0);
    window.run_steps(2);
    let at = window.get_by_label(&in_the_middle(&window)).rect().center();
    tap(&mut window, at);
    window.run();
    assert!(!is_open(&window));
    window
        .get_by_label(&in_the_middle(&window))
        .click_accesskit();
    window.run();
    assert!(is_open(&window));
}

#[test]
fn a_tap_opens_a_mail_as_soon_as_the_list_looks_still() {
    let sharp = |builder: Builder| builder.with_pixels_per_point(3.0);
    for up in [150.0, 300.0, 500.0] {
        let (mut window, _) = phone_with(sharp);
        swipe(&mut window, pos2(200.0, 700.0), up);
        let mut frames = 0;
        while drift(&mut window) >= 0.5 {
            frames += 1;
        }
        assert!(frames < 130, "about two seconds: {frames}");

        let mail = in_the_middle(&window);
        let at = window.get_by_label(&mail).rect().center();
        tap(&mut window, at);
        window.run();
        let subject = window.get_by(|node| node.level() == Some(1));
        let subject = name(&subject.accesskit_node());
        assert!(mail.contains(&subject), "{mail} was tapped, not {subject}");
        window.get_by_label("Close");
    }
}

/// How far the list moves up in the next frame.
fn drift(window: &mut Window) -> f32 {
    let line = in_the_middle(window);
    let top = |window: &Window| window.get_by_label(&line).rect().top();
    let before = top(window);
    window.step();
    before - top(window)
}

/// On a computer the wheel and the button belong to different fingers.
#[test]
fn a_click_counts_while_the_list_springs_back() {
    use egui::{MouseWheelSource, MouseWheelUnit};
    let (mut window, _) = phone();
    let wheel = |window: &mut Window, points: f32, phase, source| {
        window.input_mut().events.push(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, -points),
            phase,
            source,
            modifiers: egui::Modifiers::NONE,
        });
        window.step();
    };
    window.hover_at(pos2(200.0, 400.0));
    window.step();
    scroll(&mut window, 10_000.0);
    window.run();
    let end = list_place(&window);
    let momentum = MouseWheelSource::Momentum;
    wheel(&mut window, 0.0, TouchPhase::Start, momentum);
    for _ in 0..3 {
        wheel(&mut window, 40.0, TouchPhase::Move, momentum);
    }
    window.run_steps(2);
    assert_ne!(list_place(&window), end, "it bounces");

    let at = line(&window, "Faktura VAT nr FT/0097").rect().center();
    window.hover_at(at);
    window.drag_at(at);
    window.drop_at(at);
    window.run();
    assert!(is_open(&window));
}

#[test]
fn a_list_that_was_left_moving_stands_still_when_it_is_back() {
    let (mut window, outside) = phone();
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

    // The same with the summaries
    finish_summaries(&mut window, &outside, Ok("Zdanie numer jeden."));
    let top = |window: &Window| window.get_by_label_contains("● Aktywny").rect().top();
    swipe(&mut window, pos2(200.0, 700.0), 200.0);
    let inbox = tab(&window, "Inbox");
    tap(&mut window, inbox);
    window.run();
    let summary = tab(&window, "Summary");
    tap(&mut window, summary);
    window.step();
    let place = top(&window);
    window.run();
    assert_eq!(top(&window), place);
}

/// The summaries stop as the list of mail does, and press nothing meanwhile.
#[test]
fn a_tap_on_moving_summaries_only_stops_them() {
    use mail_app_core::Effect;
    let (mut window, outside) = phone();
    finish_summaries(&mut window, &outside, Err("Brak pamięci"));
    let retry = |window: &Window| {
        let buttons = window.query_all_by_label("Retry").map(|it| it.rect());
        let mut in_sight = buttons.filter(|it| (300.0..600.0).contains(&it.center().y));
        in_sight.next().expect("a button in the middle").center()
    };
    swipe(&mut window, pos2(100.0, 700.0), 200.0);
    window.run_steps(6);
    let at = retry(&window);
    tap(&mut window, at);
    let stopped = retry(&window);
    window.run();
    assert_eq!(retry(&window), stopped);
    assert_eq!(outside.take_effects(), []);

    tap(&mut window, stopped);
    window.run_steps(3);
    let effects = outside.take_effects();
    assert!(
        matches!(effects[..], [Effect::Summarize { .. }]),
        "{effects:?}"
    );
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

/// A computer can have a touch screen and a mouse.
#[test]
fn the_mouse_keeps_the_scroll_bar_after_a_touch() {
    let (mut window, _) = setup(DESKTOP)
        .configure(|builder| builder.with_step_dt(1.0 / 60.0).with_max_steps(300))
        .open();
    // Beside the list, where nothing happens
    tap(&mut window, pos2(800.0, 400.0));
    window.run();
    let before = list_place(&window);
    let bar = window.get_by_role(Role::ScrollBar).rect();
    let at = pos2(bar.center().x, bar.top() + 20.0);
    window.hover_at(at);
    window.drag_at(at);
    for step in 1..=10u8 {
        window.hover_at(at + vec2(0.0, 15.0 * f32::from(step)));
    }
    window.drop_at(at + vec2(0.0, 150.0));
    window.run();
    assert_ne!(list_place(&window), before);
    assert!(!is_open(&window));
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
