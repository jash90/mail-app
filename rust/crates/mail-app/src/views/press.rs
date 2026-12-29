//! What all controls have in common: they are large enough for a finger, turn
//! the pointer into a hand, answer to Tab and Enter and show who has the keyboard.

use crate::theme::ACCENT;
use egui::{CursorIcon, Id, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo};

/// The least a finger hits.
const TARGET: f32 = 44.0;

const RING: f32 = 2.0;

/// The space between a control and its ring.
const GAP: f32 = 2.0;

/// Senses presses where a control is drawn, and around it when it is small.
pub fn sense(ui: &Ui, drawn: Rect, id: Id) -> Response {
    let size = drawn.size().max(Vec2::splat(TARGET));
    let target = Rect::from_center_size(drawn.center(), size);
    let response = ui.interact(target, id, Sense::click());
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Names a control for screen readers and for tests.
pub fn name(ui: &Ui, response: &Response, role: Role, name: &str) {
    response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), name));
}

/// The ring around a small control that has the keyboard.
pub fn ring_around(ui: &Ui, response: &Response, drawn: Rect, radius: f32) {
    let outside = GAP + RING;
    paint_ring(ui, response, drawn.expand(outside), radius + outside);
}

/// The ring of a control that has no room around it.
pub fn ring_within(ui: &Ui, response: &Response, drawn: Rect, radius: f32) {
    paint_ring(ui, response, drawn, radius);
}

fn paint_ring(ui: &Ui, response: &Response, rect: Rect, radius: f32) {
    if response.has_focus() {
        let ring = Stroke::new(RING, ACCENT);
        ui.painter()
            .rect_stroke(rect, radius, ring, StrokeKind::Inside);
    }
}
