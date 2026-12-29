//! What the app is doing for the summaries right now.

use super::spinner;
use crate::theme::{self, ACCENT, NORMAL, SM, ZINC_900};
use egui::{Align, Frame, Label, Layout, Margin, Ui, vec2};

const SPINNER: f32 = 20.0;

pub fn show(ui: &mut Ui, text: &str) {
    Frame::new()
        .fill(ZINC_900)
        .corner_radius(12)
        .inner_margin(Margin::symmetric(16, 12))
        .outer_margin(Margin {
            left: 16,
            right: 16,
            top: 0,
            bottom: 12,
        })
        .show(ui, |ui| {
            let size = vec2(ui.available_width(), SPINNER);
            ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(size.x);
                spinner::show(ui, SPINNER);
                ui.add_space(12.0);
                let mut text = theme::text(text, SM, NORMAL, ACCENT);
                text.wrap.max_rows = 2;
                ui.add(Label::new(text).wrap());
            });
        });
}
