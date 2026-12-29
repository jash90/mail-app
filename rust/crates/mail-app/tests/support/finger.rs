//! A finger on a phone, frame by frame.

use super::*;
use egui::{Event, Pos2, TouchDeviceId, TouchId, TouchPhase, vec2};

pub const SUBJECT: &str = "Oferta na nową stronę";

pub type Builder = egui_kittest::HarnessBuilder<mail_app::MailWindow>;

pub fn phone() -> (Window, Outside) {
    phone_with(|builder| builder)
}

pub fn phone_with(change: impl FnOnce(Builder) -> Builder) -> (Window, Outside) {
    setup(PHONE)
        .configure(|builder| change(builder.with_step_dt(1.0 / 60.0).with_max_steps(300)))
        .open()
}

/// The events that winit makes of a touch.
pub fn events(phase: TouchPhase, pos: Pos2) -> Vec<Event> {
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

pub fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// One frame.
pub fn touch(window: &mut Window, phase: TouchPhase, pos: Pos2) {
    window.input_mut().events.extend(events(phase, pos));
    window.step();
}

pub fn tap(window: &mut Window, at: Pos2) {
    touch(window, TouchPhase::Start, at);
    window.run_steps(3);
    touch(window, TouchPhase::End, at);
}

/// Draws a finger up by this many points, in twelve frames.
pub fn swipe(window: &mut Window, from: Pos2, up: f32) {
    touch(window, TouchPhase::Start, from);
    for step in 1..=12u8 {
        let to = from - vec2(0.0, up * f32::from(step) / 12.0);
        touch(window, TouchPhase::Move, to);
    }
    touch(window, TouchPhase::End, from - vec2(0.0, up));
}

pub fn is_open(window: &Window) -> bool {
    window.query_by_label("Close").is_some()
}

/// Where some line of the list is, which tells how far it is scrolled.
pub fn list_place(window: &Window) -> (String, f32) {
    let first = &list(window)[3];
    let first = first.trim_start_matches("# ").to_owned();
    let top = window.get_by_label(&first).rect().top();
    (first, top)
}

/// The name of a line in the lower half of the list.
pub fn in_the_middle(window: &Window) -> String {
    let lines = list(window).into_iter();
    let mut lines = lines.filter(|line| !line.starts_with('#'));
    let is_low = |line: &String| window.get_by_label(line).rect().top() > 450.0;
    lines.find(is_low).expect("a line")
}
