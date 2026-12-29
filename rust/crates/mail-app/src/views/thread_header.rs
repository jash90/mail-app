//! The subject of the thread and the way back.

use super::{heading, press};
use crate::icons::Icon;
use crate::theme::{self, BOLD, XL3};
use egui::accesskit::Role;
use egui::{Align, Color32, Rect, Ui, Vec2, pos2, vec2};
use mail_app_core::Intent;

const PADDING: f32 = 16.0;

/// The icon with the space around it.
const CLOSE: f32 = 40.0;

/// With the space below.
pub const HEIGHT: f32 = PADDING + CLOSE + PADDING + 16.0;

pub fn show(ui: &Ui, rect: Rect, subject: &str, intents: &mut Vec<Intent>) {
    let line = Rect::from_min_max(
        rect.min + Vec2::splat(PADDING),
        pos2(rect.right() - PADDING, rect.top() + PADDING + CLOSE),
    );
    let (place, close) = line.split_left_right_at_x(line.right() - CLOSE);
    let place = place.shrink2(vec2(0.0, (CLOSE - XL3.1) / 2.0));
    let text = theme::text(subject, XL3, BOLD, Color32::WHITE);
    let id = ui.scope_id().with("subject");
    heading::show(ui, place, id, text, 1, Align::Center);

    let response = press::sense(ui, close, ui.scope_id().with("close"));
    press::name(ui, &response, Role::Button, "Close");
    Icon::Close.paint(ui.painter(), close.center(), 24.0, Color32::WHITE);
    press::ring_within(ui, &response, close, CLOSE / 2.0);
    if press::is_pressed(ui, &response) {
        intents.push(Intent::CloseThread);
    }
}
