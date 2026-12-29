//! The language model on this device: what can be done with it, its card, and
//! below it how to stop a download or why it failed.

use super::model_card;
use super::text_button::{self, Look};
use crate::theme::{self, NORMAL, RED_400, SEMIBOLD, SM, XS, ZINC_400, ZINC_500, ZINC_800};
use egui::{Align2, Label, Ui, vec2};
use mail_app_core::{Intent, LocalModel, ModelState};

/// While there is nothing below the card.
pub const HEIGHT: f32 = XS.1 + 8.0 + model_card::HEIGHT + 8.0;

const CANCEL: Look = Look {
    size: SM,
    fill: ZINC_800,
    padding: vec2(16.0, 12.0),
    radius: 22.0,
};

/// Returns whether the user wants to delete the model.
pub fn show(ui: &mut Ui, model: &LocalModel, can_delete: bool, intents: &mut Vec<Intent>) -> bool {
    let hint = "Dotknij aby pobrać i aktywować. Przytrzymaj aby usunąć.";
    ui.add(Label::new(theme::text(hint, XS, NORMAL, ZINC_500)));
    ui.add_space(8.0);
    let pressed = model_card::show(ui, model);
    ui.add_space(8.0);
    if pressed.is_tapped && model.can_download() {
        intents.push(Intent::DownloadModel);
    }

    if model.can_cancel() {
        let button = text_button::size(ui, "Anuluj", &CANCEL);
        let (_, row) = ui.allocate_space(vec2(ui.available_width(), button.y));
        let place = Align2::RIGHT_CENTER.align_size_within_rect(button, row);
        let id = ui.scope_id().with("cancel the download");
        if text_button::show(ui, place, id, "Anuluj", &CANCEL) {
            intents.push(Intent::CancelDownload);
        }
    }
    if let ModelState::Failed(message) = model.state() {
        let title = "Błąd pobierania";
        ui.add(Label::new(theme::text(title, SM, SEMIBOLD, RED_400)));
        ui.add_space(4.0);
        ui.add(Label::new(theme::text(message, SM, NORMAL, ZINC_400)));
    }
    pressed.is_held && can_delete
}
