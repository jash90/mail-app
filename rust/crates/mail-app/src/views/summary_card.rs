//! One mail in a few words.

use super::spinner;
use super::text_button::{self, Look};
use crate::theme::{
    self, BASE, INDIGO_400, INDIGO_600, MEDIUM, NORMAL, RED_400, SEMIBOLD, SM, XS, ZINC_300,
    ZINC_900,
};
use egui::text::TextWrapping;
use egui::{Align2, Color32, Frame, Label, Margin, Ui, vec2};
use mail_app_core::{Intent, SummaryItem, SummaryState};

const RETRY: Look = Look {
    size: XS,
    fill: INDIGO_600,
    padding: vec2(12.0, 6.0),
    radius: 8.0,
};

pub fn show(ui: &mut Ui, item: &SummaryItem, intents: &mut Vec<Intent>) {
    let frame = Frame::new()
        .fill(ZINC_900)
        .corner_radius(12)
        .inner_margin(Margin::same(16))
        .outer_margin(Margin {
            bottom: 12,
            ..Margin::ZERO
        });
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let sender = theme::text(&item.sender, SM, SEMIBOLD, INDIGO_400);
        ui.add(lines(sender, 1));
        ui.add_space(4.0);
        let subject = theme::text(&item.subject, BASE, MEDIUM, Color32::WHITE);
        ui.add(lines(subject, 2));
        match &item.state {
            SummaryState::Loading => {
                ui.add_space(12.0);
                spinner::show(ui, 20.0);
            }
            SummaryState::Ready(summary) => {
                ui.add_space(8.0);
                ui.add(Label::new(theme::text(summary, SM, NORMAL, ZINC_300)));
            }
            SummaryState::Failed(message) => {
                ui.add_space(8.0);
                if failed(ui, item, message) {
                    intents.push(Intent::RetrySummary(item.thread_id.clone()));
                }
            }
        }
    });
}

/// A text that ends with an ellipsis after this many lines.
fn lines(mut text: egui::text::LayoutJob, count: usize) -> Label {
    text.wrap.max_rows = count;
    text.wrap.break_anywhere = count == 1;
    Label::new(text).wrap().show_tooltip_when_elided(false)
}

/// Why there is no summary, and at the right the way to try again.
fn failed(ui: &mut Ui, item: &SummaryItem, message: &str) -> bool {
    let button = text_button::size(ui, "Retry", &RETRY);
    let mut error = theme::text(format!("Error: {message}"), SM, NORMAL, RED_400);
    error.wrap = TextWrapping::wrap_at_width(ui.available_width() - 12.0 - button.x);
    let error = ui.painter().layout_job(error);

    let height = error.size().y.max(button.y);
    let (_, row) = ui.allocate_space(vec2(ui.available_width(), height));
    let text = Align2::LEFT_CENTER.align_size_within_rect(error.size(), row);
    ui.place(text, Label::new(error));
    let place = Align2::RIGHT_CENTER.align_size_within_rect(button, row);
    let id = ui.scope_id().with(("retry", &item.thread_id));
    text_button::show(ui, place, id, "Retry", &RETRY)
}
