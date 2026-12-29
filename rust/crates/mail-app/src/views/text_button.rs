//! A button that is a word on a coloured ground.

use super::press;
use crate::theme::{self, SEMIBOLD, Size};
use egui::accesskit::Role;
use egui::{Color32, Id, Rect, Ui, Vec2};

pub struct Look {
    pub size: Size,
    pub fill: Color32,
    /// Around the word.
    pub padding: Vec2,
    pub radius: f32,
}

/// The size of a button with this word.
pub fn size(ui: &Ui, word: &str, look: &Look) -> Vec2 {
    let text = theme::text(word, look.size, SEMIBOLD, Color32::WHITE);
    ui.painter().layout_job(text).size() + 2.0 * look.padding
}

/// Returns whether it was pressed.
pub fn show(ui: &Ui, place: Rect, id: Id, word: &str, look: &Look) -> bool {
    let response = press::sense(ui, place, id);
    press::name(ui, &response, Role::Button, word);
    let fill = if response.hovered() {
        look.fill.lerp_to_gamma(Color32::WHITE, 0.1)
    } else {
        look.fill
    };
    ui.painter().rect_filled(place, look.radius, fill);
    let text = theme::text(word, look.size, SEMIBOLD, Color32::WHITE);
    let galley = ui.painter().layout_job(text);
    let corner = place.center() - galley.size() / 2.0;
    ui.painter().galley(corner, galley, Color32::WHITE);
    press::ring_around(ui, &response, place, look.radius);
    press::is_pressed(ui, &response)
}
