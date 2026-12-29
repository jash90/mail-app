//! The name of the folder.

use super::heading;
use crate::icons::Icon;
use crate::theme::{self, ACCENT, BOLD, XL4};
use egui::{Align, Color32, Margin, Rect, Ui, pos2};

const PADDING: Margin = Margin {
    left: 24,
    right: 24,
    top: 24,
    bottom: 8,
};
const ICON: f32 = 20.0;

pub const HEIGHT: f32 = 24.0 + XL4.1 + 8.0;

pub fn show(ui: &Ui, rect: Rect) {
    let line = rect - PADDING;
    let icon = pos2(line.left() + ICON / 2.0, line.center().y);
    Icon::Folder.paint(ui.painter(), icon, ICON, ACCENT);
    let title = line.with_min_x(line.left() + ICON + 8.0);
    let text = theme::text("Inbox", XL4, BOLD, Color32::WHITE);
    let id = ui.scope_id().with("name of the folder");
    heading::show(ui, title, id, text, 1, Align::Min);
}
