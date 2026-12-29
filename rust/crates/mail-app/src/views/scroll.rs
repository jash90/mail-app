//! Lists that scroll with the wheel, with their bar and with a finger.

use super::finger;
use egui::containers::scroll_area::{DragScroll, ScrollSource};
use egui::{ScrollArea, Ui};

/// The lists of these systems have no bar that a finger could grab.
const IS_PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// A vertical list that fills the rest of the `ui`.
///
/// egui lets a finger push a list only after it has seen one, which is too late
/// for the first touch, and from then on the mouse drags the list as well. So
/// this one is always ready, and lets go when a button of a mouse is pressed.
pub fn area(ui: &Ui) -> ScrollArea {
    let is_finger = finger::is_pointer(ui);
    let is_pressed = ui.input(|input| input.pointer.any_down() || input.pointer.any_released());
    let has_touch_screen = IS_PHONE || ui.input(|input| input.has_touch_screen());
    let drag = if is_pressed && !is_finger {
        DragScroll::Never
    } else {
        DragScroll::Always
    };
    ScrollArea::vertical()
        .auto_shrink(false)
        .scroll_source(ScrollSource {
            // At the edge of the screen a finger is after the line, not the bar
            scroll_bar: !has_touch_screen,
            drag,
            mouse_wheel: true,
        })
}
