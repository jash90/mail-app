//! What stands in place of a thread that the app does not know.

use super::press;
use crate::theme::{self, INDIGO_400, LG, NORMAL, RED_400, SM};
use egui::accesskit::Role;
use egui::{Align, Color32, Label, Layout, Rect, Ui, UiBuilder, vec2};
use mail_app_core::Intent;

pub fn show(ui: &mut Ui, rect: Rect, intents: &mut Vec<Intent>) {
    let height = LG.1 + 16.0 + SM.1;
    let place = Rect::from_center_size(rect.center(), vec2(rect.width() - 32.0, height));
    let builder = UiBuilder::new()
        .max_rect(place)
        .layout(Layout::top_down(Align::Center));
    ui.scope_builder(builder, |ui| {
        let failed = theme::text("Failed to load thread", LG, NORMAL, RED_400);
        ui.add(Label::new(failed));
        ui.add_space(16.0);
        let back = theme::text("Go back", SM, NORMAL, INDIGO_400);
        let back = ui.painter().layout_job(back);
        let (_, drawn) = ui.allocate_space(back.size());
        let response = press::sense(ui, drawn, ui.scope_id().with("back"));
        press::name(ui, &response, Role::Button, "Go back");
        ui.painter().galley(drawn.min, back, Color32::WHITE);
        press::ring_around(ui, &response, drawn, 4.0);
        if press::is_pressed(ui, &response) {
            intents.push(Intent::CloseThread);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;

    /// No mail of the demo gets this far.
    #[test]
    fn it_says_what_happened_and_leads_back() {
        let screen = |ui: &mut Ui, intents: &mut Vec<Intent>| show(ui, ui.max_rect(), intents);
        let mut harness = Harness::new_ui_state(screen, Vec::new());
        harness.get_by_label("Failed to load thread");
        assert!(harness.get_by_label("Go back").rect().height() >= 44.0);
        harness.get_by_label("Go back").click();
        harness.run();
        assert_eq!(harness.state()[..], [Intent::CloseThread]);
    }
}
