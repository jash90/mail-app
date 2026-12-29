//! The bar at the bottom that leads from one tab to the other.

use super::press;
use crate::icons::Icon;
use crate::theme::{ACCENT, INACTIVE, ZINC_800};
use egui::accesskit::Role;
use egui::{Rangef, Rect, Ui, UiBuilder, vec2};
use mail_app_core::{Intent, Tab};

pub const HEIGHT: f32 = 49.0;

const TABS: [(Tab, &str, Icon); 2] = [
    (Tab::Inbox, "Inbox", Icon::Folder),
    (Tab::Summary, "Summary", Icon::MagicWand),
];

/// The line above the bar goes from one end of `line` to the other.
pub fn show(ui: &mut Ui, rect: Rect, line: Rangef, selected: Tab, intents: &mut Vec<Intent>) {
    // One pixel, as thin as the screen allows
    let thickness = 1.0 / ui.pixels_per_point();
    let line = Rect::from_x_y_ranges(line, rect.top()..=rect.top() + thickness);
    ui.painter().rect_filled(line, 0.0, ZINC_800);

    let bar = UiBuilder::new()
        .max_rect(rect)
        .accessibility_role(Role::TabList);
    ui.scope_builder(bar, |ui| {
        let size = vec2(rect.width() / TABS.len() as f32, rect.height());
        let mut corner = rect.min;
        for (tab, name, icon) in TABS {
            let place = Rect::from_min_size(corner, size);
            corner.x += size.x;
            let response = press::sense(ui, place, ui.scope_id().with(name));
            let is_selected = tab == selected;
            press::name(ui, &response, Role::Tab, name);
            ui.accesskit_node_builder(response.id, |node| node.set_selected(is_selected));
            let color = if is_selected { ACCENT } else { INACTIVE };
            icon.paint(ui.painter(), place.center(), 25.0, color);
            press::ring_within(ui, &response, place.shrink(4.0), 8.0);
            if press::is_pressed(ui, &response) {
                intents.push(Intent::SelectTab(tab));
            }
        }
    });
}
