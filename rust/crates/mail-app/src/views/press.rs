//! What all controls have in common: they are large enough for a finger, turn
//! the pointer into a hand, answer to Tab and Enter, come into sight with the
//! keyboard and show who has it.

use crate::theme::ACCENT;
use egui::{
    Context, CursorIcon, Id, PointerButton, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui,
    Vec2, WidgetInfo,
};
use std::sync::Arc;

/// The least a finger hits.
const TARGET: f32 = 44.0;

const RING: f32 = 2.0;

/// The space between a control and its ring.
const GAP: f32 = 2.0;

/// A press that lasts this long is meant as holding, in seconds. The current
/// app counts the same.
pub const HOLD: f64 = 0.5;

/// Before the first frame.
///
/// egui takes a finger that rests for a long press, and from then on it no
/// longer pushes the list. So a press stays one, however long it lasts, and
/// what has a use for holding counts itself, with [`start`].
pub fn configure(ctx: &Context) {
    ctx.options_mut(|options| options.input_options.max_click_duration = f64::INFINITY);
    let note = |ui: &mut Ui| {
        if ui.input(|input| input.pointer.any_pressed()) {
            let now = ui.input(|input| input.time);
            ui.data_mut(|data| data.insert_temp(start_id(), now));
        }
    };
    ctx.on_begin_pass("the start of a press", Arc::new(note));
}

/// When the press began that goes on, or that ended in this frame. egui itself
/// forgets it with the release.
pub fn start(ctx: &Context) -> f64 {
    ctx.data(|data| data.get_temp(start_id())).unwrap_or(0.0)
}

/// How long that press lasts, in seconds.
pub fn duration(ctx: &Context) -> f64 {
    ctx.input(|input| input.time) - start(ctx)
}

/// Says that the press which begins in this frame has done its work: it stopped
/// a list.
pub fn spend(ctx: &Context) {
    let start = start(ctx);
    ctx.data_mut(|data| data.insert_temp(spent_id(), start));
}

/// Whether the control was pressed, with a pointer, a key or by a screen reader.
pub fn is_pressed(ui: &Ui, response: &Response) -> bool {
    let spent: Option<f64> = ui.data(|data| data.get_temp(spent_id()));
    let is_spent = spent == Some(start(ui)) && response.clicked_by(PointerButton::Primary);
    response.clicked() && !is_spent
}

fn start_id() -> Id {
    Id::unique("the start of a press")
}

fn spent_id() -> Id {
    Id::unique("the start of a press that stopped a list")
}

/// Senses presses where a control is drawn, and around it when it is small.
pub fn sense(ui: &Ui, drawn: Rect, id: Id) -> Response {
    sense_as(ui, drawn, id, Sense::click())
}

/// Without `Sense::FOCUSABLE` Tab goes past the control.
pub fn sense_as(ui: &Ui, drawn: Rect, id: Id, sense: Sense) -> Response {
    let size = drawn.size().max(Vec2::splat(TARGET));
    let target = Rect::from_center_size(drawn.center(), size);
    let response = ui.interact(target, id, sense);
    if response.hovered() || response.is_pointer_button_down_on() {
        ui.set_cursor_icon(CursorIcon::PointingHand);
    }
    if gets_keyboard(ui, &response) {
        ui.scroll_to_rect(target.expand(GAP + RING), None);
    }
    response
}

/// Whether the control has the keyboard since this frame. `gained_focus` of
/// egui misses the arrows and what the app itself moved.
pub fn gets_keyboard(ctx: &Context, response: &Response) -> bool {
    /// The control with the keyboard, the first frame in which it had it, and the last.
    type Holder = Option<(Id, u64, u64)>;

    if !response.has_focus() {
        return false;
    }
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|data| {
        let holder: &mut Holder = data.get_temp_mut_or_default(Id::unique("the keyboard"));
        let since = match *holder {
            Some((id, since, last)) if id == response.id && last + 1 >= frame => since,
            _ => frame,
        };
        *holder = Some((response.id, since, frame));
        since == frame
    })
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
