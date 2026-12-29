//! Lists and texts that scroll with the wheel, with their bar, with a finger and
//! with the keyboard.

use super::keys::Step;
use super::{IS_PHONE, finger, press};
use egui::containers::scroll_area::{DragScroll, ScrollSource, State};
use egui::{Id, Rect, ScrollArea, Ui, vec2};

/// A list that is slower looks still, because it moves by less than a point in a
/// frame. egui lets it coast on for seconds. In points per second.
const STILL: f32 = 50.0;

/// How far an arrow key scrolls, and what stays in sight when a page is turned.
const LINE: f32 = 40.0;

/// How a list has scrolled when it was shown last.
#[derive(Clone, Copy)]
struct Last {
    id: Id,
    state: State,
    frame: u64,
}

/// Shows something longer than its place, which the keys scroll.
pub fn show<R>(ui: &mut Ui, steps: &[Step], add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    show_viewport(ui, |ui, viewport| {
        let inner = add_contents(ui);
        let end = (ui.min_rect().height() - viewport.height()).max(0.0);
        let page = (viewport.height() - LINE).max(LINE);
        let mut top = viewport.top();
        for step in steps {
            let to = match step {
                Step::Up => top - LINE,
                Step::Down => top + LINE,
                Step::PageUp => top - page,
                Step::PageDown => top + page,
                Step::Start => 0.0,
                Step::End => end,
            };
            top = to.clamp(0.0, end);
        }
        if !steps.is_empty() {
            ui.scroll_with_delta(vec2(0.0, viewport.top() - top));
        }
        inner
    })
}

/// A vertical list that fills the rest of the `ui`. The contents get the part of
/// it that is in sight.
pub fn show_viewport<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui, Rect) -> R) -> R {
    let place = ui.available_rect_before_wrap();
    let memory = ui.scope_id().with("how it scrolled");
    let last: Option<Last> = ui.data(|data| data.get_temp(memory));
    let frame = ui.cumulative_frame_nr();
    let speed = last.map_or(0.0, |last| last.state.velocity().y.abs());

    let pressed = ui.input(|input| {
        let position = input.pointer.interact_pos();
        position.filter(|_| input.pointer.any_pressed())
    });
    // A press of the mouse stops nothing
    let is_stopped = speed > STILL && finger::is_pointer(ui);
    if is_stopped && pressed.is_some_and(|at| place.contains(at)) {
        press::spend(ui);
    }

    let mut area = area(ui);
    if let Some(last) = last
        && last.frame + 1 < frame
        && speed > 0.0
    {
        // It was left while it moved, and would go on now that it is back
        State::default().store(ui, last.id);
        area = area.vertical_scroll_offset(last.state.clamped_offset().y);
    }
    let shown = area.show_viewport(ui, add_contents);
    let (id, state) = (shown.id, shown.state);
    ui.data_mut(|data| data.insert_temp(memory, Last { id, state, frame }));
    shown.inner
}

/// egui lets a finger push a list only after it has seen one, which is too late
/// for the first touch, and from then on the mouse drags the list as well. So
/// this one is always ready, and lets go when a button of a mouse is pressed.
fn area(ui: &Ui) -> ScrollArea {
    let is_finger = finger::is_pointer(ui);
    let is_pressed = ui.input(|input| input.pointer.any_down() || input.pointer.any_released());
    let drag = if is_pressed && !is_finger {
        DragScroll::Never
    } else {
        DragScroll::Always
    };
    ScrollArea::vertical()
        .auto_shrink(false)
        .scroll_source(ScrollSource {
            // At the edge of the screen a finger is after the line, not the bar
            scroll_bar: !(IS_PHONE || is_finger),
            drag,
            mouse_wheel: true,
        })
}
