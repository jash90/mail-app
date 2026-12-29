//! The heading above the mail of a day.

use super::heading;
use crate::theme::{self, SEMIBOLD, SM, ZINC_400};
use egui::{Align, Id, Margin, Rect, Ui};

/// Above, below and beside the text.
const PADDING: Margin = Margin {
    left: 20,
    right: 20,
    top: 16,
    bottom: 6,
};

pub const HEIGHT: f32 = 16.0 + SM.1 + 6.0;

pub fn show(ui: &Ui, rect: Rect, id: Id, label: &str) {
    let text = theme::text(label, SM, SEMIBOLD, ZINC_400);
    heading::show(ui, rect - PADDING, id, text, 3, Align::Min);
}
