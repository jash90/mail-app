//! The title of the Summary tab, and the way to start again.

use super::{heading, press};
use crate::icons::Icon;
use crate::theme::{self, ACCENT, BOLD, XL2};
use egui::accesskit::Role;
use egui::{Align, Align2, Color32, Ui, Vec2, vec2};
use mail_app_core::Intent;

const PADDING: f32 = 16.0;
const REFRESH: f32 = 18.0;

pub fn show(ui: &mut Ui, can_refresh: bool, intents: &mut Vec<Intent>) {
    let size = vec2(ui.available_width(), PADDING + XL2.1 + PADDING);
    let (_, rect) = ui.allocate_space(size);
    let line = rect.shrink(PADDING);
    let icon = Align2::RIGHT_CENTER.align_size_within_rect(Vec2::splat(REFRESH), line);
    let title = line.with_max_x(icon.left() - PADDING);
    let text = theme::text("AI Summary", XL2, BOLD, Color32::WHITE);
    let id = ui.scope_id().with("title");
    heading::show(ui, title, id, text, 1, Align::Min);
    if !can_refresh {
        return;
    }

    let response = press::sense(ui, icon, ui.scope_id().with("refresh"));
    press::name(ui, &response, Role::Button, "Refresh");
    Icon::Refresh.paint(ui.painter(), icon.center(), REFRESH, ACCENT);
    press::ring_around(ui, &response, icon, 4.0);
    if press::is_pressed(ui, &response) {
        intents.push(Intent::RestartSummaries);
    }
}
