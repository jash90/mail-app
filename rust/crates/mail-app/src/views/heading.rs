//! A heading in one line, which a screen reader can jump to.

use crate::theme;
use egui::text::LayoutJob;
use egui::{Align, Color32, Id, Rect, Role, Sense, Ui, WidgetInfo, vec2};

/// Level 1 names the screen. The text begins at the left edge of its place, or
/// stands in the middle.
pub fn show(ui: &Ui, place: Rect, id: Id, text: LayoutJob, level: usize, align: Align) {
    let response = ui.interact(place, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &text.text));
    ui.accesskit_node_builder(id, |node| node.set_level(level));

    let galley = ui
        .painter()
        .layout_job(theme::one_line(text, place.width()));
    let free = place.width() - galley.size().x;
    let start = place.min + vec2(free * align.to_factor(), 0.0);
    ui.painter().galley(start, galley, Color32::WHITE);
}
