//! The card of the language model: a tap downloads it, holding it deletes it.

use super::press::{self, HOLD};
use crate::theme::{
    self, BLUE_400, BLUE_500, NORMAL, SEMIBOLD, SM, XS, ZINC_400, ZINC_500, ZINC_700, ZINC_800,
    ZINC_900,
};
use egui::accesskit::{Action, Role};
use egui::{
    Color32, Key, PointerButton, Rect, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2,
    vec2,
};
use mail_app_core::LocalModel;
use std::time::Duration;

/// A border, a padding and two lines of text.
pub const HEIGHT: f32 = 2.0 * (BORDER + PADDING) + SM.1 + XS.1;

const BORDER: f32 = 2.0;
const PADDING: f32 = 12.0;
const RADIUS: f32 = 12.0;
const BAR: egui::Vec2 = vec2(80.0, 4.0);

pub struct Pressed {
    pub is_tapped: bool,
    /// Or what stands for it: a right click, the menu of a screen reader, or
    /// the Delete key.
    pub is_held: bool,
}

pub fn show(ui: &mut Ui, model: &LocalModel) -> Pressed {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), HEIGHT));
    let id = ui.scope_id().with("model");
    // Nothing can be done with the card while the model loads
    let is_enabled = model.progress().is_none();
    let is_active = is_enabled && !model.can_download();
    let response = if is_enabled {
        press::sense(ui, rect, id)
    } else {
        ui.interact(rect, id, Sense::hover())
    };
    let label = model.file().label;
    let (size, status) = (model.size(), model.status());
    let name = format!("{label}, {size}, {status}");
    response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, &name));
    ui.accesskit_node_builder(id, |node| node.add_action(Action::ShowContextMenu));

    let (fill, border, title) = if is_active {
        (ZINC_800, BLUE_500, BLUE_400)
    } else {
        (ZINC_900, Color32::TRANSPARENT, Color32::WHITE)
    };
    let painter = ui.painter();
    let border = Stroke::new(BORDER, border);
    painter.rect(rect, RADIUS, fill, border, StrokeKind::Inside);
    let content = rect.shrink(BORDER + PADDING);
    let right = match model.progress() {
        Some(progress) => {
            show_progress(ui, content, progress, &status);
            BAR.x
        }
        None => {
            let color = if is_active { BLUE_400 } else { ZINC_500 };
            let status = painter.layout_job(theme::text(status, XS, NORMAL, color));
            let width = status.size().x;
            let place = pos2(content.right() - width, content.center().y - XS.1 / 2.0);
            painter.galley(place, status, color);
            width
        }
    };
    let room = content.width() - right - 8.0;
    let label = theme::one_line(theme::text(label, SM, SEMIBOLD, title), room);
    painter.galley(content.min, painter.layout_job(label), title);
    let size = painter.layout_job(theme::text(size, XS, NORMAL, ZINC_500));
    painter.galley(content.min + vec2(0.0, SM.1), size, ZINC_500);
    press::ring_around(ui, &response, rect, RADIUS);

    pressed(ui, &response)
}

/// The percentage above a bar, at the right of the card.
fn show_progress(ui: &Ui, content: Rect, progress: f32, percent: &str) {
    let painter = ui.painter();
    let height = XS.1 + 4.0 + BAR.y;
    let top = content.center().y - height / 2.0;
    let percent = painter.layout_job(theme::text(percent, XS, NORMAL, ZINC_400));
    let start = content.right() - percent.size().x;
    painter.galley(pos2(start, top), percent, ZINC_400);

    let corner = pos2(content.right() - BAR.x, top + height - BAR.y);
    let bar = Rect::from_min_size(corner, BAR);
    painter.rect_filled(bar, BAR.y / 2.0, ZINC_700);
    let done = bar.with_max_x(bar.left() + BAR.x * progress);
    painter.rect_filled(done, BAR.y / 2.0, BLUE_500);

    let response = ui.interact(bar, ui.scope_id().with("progress"), Sense::hover());
    response.widget_info(|| WidgetInfo {
        value: Some(f64::from(progress) * 100.0),
        ..WidgetInfo::new(Role::ProgressIndicator)
    });
    ui.accesskit_node_builder(response.id, |node| {
        node.set_min_numeric_value(0.0);
        node.set_max_numeric_value(100.0);
    });
}

/// Holding is no tap, and it is told once, however long it lasts.
fn pressed(ui: &Ui, response: &Response) -> Pressed {
    let is_released = response.clicked_by(PointerButton::Primary);
    let is_down = response.is_pointer_button_down_on();
    let left = HOLD - press::duration(ui);
    if is_down && left > 0.0 {
        ui.request_repaint_after(Duration::from_secs_f64(left));
    }
    // A release can be the first that is seen of it, when a frame was late
    let is_long = (is_down || is_released) && left <= 0.0;
    let start = press::start(ui);
    let is_new = is_long
        && ui.data_mut(|data| {
            let told: &mut Option<f64> = data.get_temp_mut_or_default(response.id);
            told.replace(start) != Some(start)
        });
    Pressed {
        is_tapped: press::is_pressed(ui, response) && !(is_released && is_long),
        is_held: is_new || response.secondary_clicked() || is_asked_to_delete(ui, response),
    }
}

/// The ways to delete without a pointer.
fn is_asked_to_delete(ui: &Ui, response: &Response) -> bool {
    let has_focus = response.has_focus();
    ui.input(|input| {
        let delete = input.key_pressed(Key::Delete) || input.key_pressed(Key::Backspace);
        (has_focus && delete)
            || input.has_accesskit_action_request(response.id, Action::ShowContextMenu)
    })
}
