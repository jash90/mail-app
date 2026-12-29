//! The heading of the list, which stays in sight while it scrolls.

use super::heading;
use crate::theme::{self, BOLD, NORMAL, XL, ZINC_400};
use egui::text::LayoutJob;
use egui::{Align, Color32, Rect, Ui, vec2};

pub const HEIGHT: f32 = 8.0 + XL.1 + 8.0;

pub fn show(ui: &Ui, rect: Rect, total: usize) {
    let mut text = LayoutJob::default();
    text.append("All mail ", 0.0, theme::format(XL, BOLD, Color32::WHITE));
    let number = theme::format(XL, NORMAL, ZINC_400);
    text.append(&total.to_string(), 0.0, number);
    let place = rect.shrink2(vec2(20.0, 8.0));
    let id = ui.scope_id().with("all mail");
    heading::show(ui, place, id, text, 2, Align::Min);
}
