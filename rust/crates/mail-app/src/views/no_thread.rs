//! What stands beside the list while no mail is open.

use crate::icons::Icon;
use crate::theme::ZINC_800;
use egui::{Rect, Ui};

pub fn show(ui: &Ui, rect: Rect) {
    Icon::Envelope.paint(ui.painter(), rect.center(), 48.0, ZINC_800);
}
