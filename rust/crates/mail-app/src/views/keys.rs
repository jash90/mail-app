//! The keys that walk along a list or scroll a text.

use egui::{Event, FocusDirection, Key, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
    PageUp,
    PageDown,
    Start,
    End,
}

/// Takes these keys out of the input. The space bar turns a page if no control
/// is pressed with it.
pub fn take(ui: &Ui, with_space_bar: bool) -> Vec<Step> {
    let mut steps = Vec::new();
    ui.input_mut(|input| {
        input.events.retain(|event| {
            let step = step(event, with_space_bar);
            steps.extend(step);
            step.is_none()
        });
    });
    if steps.contains(&Step::Up) || steps.contains(&Step::Down) {
        // egui would move the keyboard as well, to the nearest control
        ui.memory_mut(|memory| memory.move_focus(FocusDirection::None));
    }
    steps
}

fn step(event: &Event, with_space_bar: bool) -> Option<Step> {
    let Event::Key {
        key,
        pressed: true,
        modifiers,
        ..
    } = event
    else {
        return None;
    };
    if modifiers.alt || modifiers.ctrl || modifiers.command {
        return None;
    }
    Some(match key {
        Key::ArrowUp => Step::Up,
        Key::ArrowDown => Step::Down,
        Key::PageUp => Step::PageUp,
        Key::PageDown => Step::PageDown,
        Key::Home => Step::Start,
        Key::End => Step::End,
        Key::Space if with_space_bar && modifiers.shift => Step::PageUp,
        Key::Space if with_space_bar => Step::PageDown,
        _ => return None,
    })
}
