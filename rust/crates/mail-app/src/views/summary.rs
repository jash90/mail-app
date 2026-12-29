//! The Summary tab: the unread mail in a few words, and the model that finds them.

use super::keys::Step;
use super::{model_section, phase_banner, scroll, summary_card, summary_header, summary_status};
use egui::{Frame, Id, Margin, Rect, Ui, UiBuilder};
use mail_app_core::{App, Intent, ModelState, Phase};

/// Beside the cards and below the last one.
const PADDING: Margin = Margin {
    left: 16,
    right: 16,
    top: 0,
    bottom: 32,
};

/// Returns whether the user wants to delete the model.
pub fn show(ui: &mut Ui, rect: Rect, app: &App, steps: &[Step], intents: &mut Vec<Intent>) -> bool {
    let has_model = *app.model().state() == ModelState::Installed;
    let builder = UiBuilder::new()
        .scope_id(Id::unique("summaries"))
        .max_rect(rect);
    let shown = ui.scope_builder(builder, |ui| {
        summary_header::show(ui, has_model, intents);
        if let Some(banner) = app.summaries().banner() {
            phase_banner::show(ui, banner);
        }
        let height = ui.available_height() - PADDING.sum().y;
        scroll::show(ui, steps, |ui| {
            let padding = Frame::new().inner_margin(PADDING);
            padding.show(ui, |ui| list(ui, height, app, intents)).inner
        })
    });
    shown.inner
}

/// `height` is what fits without scrolling.
fn list(ui: &mut Ui, height: f32, app: &App, intents: &mut Vec<Intent>) -> bool {
    let summaries = app.summaries();
    let (phase, items) = (summaries.phase(), summaries.items());
    if phase == Phase::Selecting {
        summary_status::waiting(ui, height, summaries.banner().unwrap_or_default());
        return false;
    }
    if phase == Phase::Done && items.is_empty() {
        summary_status::nothing(ui, height - model_section::HEIGHT);
    }
    for item in items {
        summary_card::show(ui, item, intents);
    }
    model_section::show(ui, app.model(), app.can_delete_model(), intents)
}
