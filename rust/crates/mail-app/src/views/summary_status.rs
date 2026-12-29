//! What stands in place of the cards while there are none.

use super::spinner;
use crate::icons::Icon;
use crate::theme::{self, BASE, DONE, LG, NORMAL, SM, ZINC_400, ZINC_600};
use egui::{Align, Label, Layout, Ui, Vec2, vec2};

/// Free space above, which puts the text a bit below the middle.
const TOP: f32 = 128.0;

/// The least space to what follows.
const BOTTOM: f32 = 16.0;

const CHECK: f32 = 32.0;
const SPINNER: f32 = 36.0;

/// The run has not begun yet.
pub fn waiting(ui: &mut Ui, height: f32, text: &str) {
    centered(ui, height, SPINNER + 16.0 + BASE.1, |ui| {
        spinner::show(ui, SPINNER);
        ui.add_space(16.0);
        ui.add(Label::new(theme::text(text, BASE, NORMAL, ZINC_400)));
    });
}

/// All mail is read.
pub fn nothing(ui: &mut Ui, height: f32) {
    let content = CHECK + 8.0 + LG.1 + 8.0 + 2.0 * SM.1;
    centered(ui, height, content, |ui| {
        let (_, icon) = ui.allocate_space(Vec2::splat(CHECK));
        Icon::Check.paint(ui.painter(), icon.center(), CHECK, DONE);
        ui.add_space(8.0);
        let title = "No unread emails to summarize";
        ui.add(Label::new(theme::text(title, LG, NORMAL, ZINC_400)));
        ui.add_space(8.0);
        let hint = "Unread inbox emails will appear here with AI summaries";
        ui.add(Label::new(theme::text(hint, SM, NORMAL, ZINC_600)));
    });
}

/// Centers the content in this height, but for the space above it.
fn centered(ui: &mut Ui, height: f32, content: f32, add: impl FnOnce(&mut Ui)) {
    let height = height.max(TOP + content + BOTTOM);
    let below = ((height - TOP - content) / 2.0).max(BOTTOM);
    let size = vec2(ui.available_width(), height);
    ui.allocate_ui_with_layout(size, Layout::top_down(Align::Center), |ui| {
        ui.set_min_size(size);
        ui.add_space(height - content - below);
        add(ui);
    });
}
