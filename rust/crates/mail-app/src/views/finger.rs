//! Tells a finger from a mouse.

use egui::{Context, Event, Id};

/// Whether the pointer is, or was at last, a finger. egui makes a pointer of
/// both, but they do not want the same: a finger pushes a list and must not
/// light up what it passes, a mouse does the opposite.
pub fn is_pointer(ctx: &Context) -> bool {
    let (touches, moves) = ctx.input(|input| {
        let is_touch = |event: &Event| matches!(event, Event::Touch { .. });
        let is_move = |event: &Event| {
            matches!(
                event,
                Event::PointerMoved(_) | Event::PointerButton { pressed: true, .. }
            )
        };
        let events = &input.raw.events;
        let touches = input.any_touches() || events.iter().any(is_touch);
        (touches, events.iter().any(is_move))
    });
    ctx.data_mut(|data| {
        let was_finger = data.get_temp_mut_or(Id::unique("the pointer is a finger"), false);
        *was_finger = touches || (*was_finger && !moves);
        *was_finger
    })
}
