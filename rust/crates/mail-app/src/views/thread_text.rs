//! The messages of a thread as plain text, where there is no web view.

use super::keys::Step;
use super::{message_line, scroll};
use crate::theme::{self, NORMAL, Size};
use egui::{Color32, Frame, Id, Label, Margin, Rect, Ui, UiBuilder};
use mail_app_core::ShownThread;

/// The size of a mail in the page.
const TEXT: Size = Size(15.0, 22.5);

pub fn show(ui: &mut Ui, rect: Rect, thread: &ShownThread<'_>, steps: &[Step]) {
    // Another thread begins at its top
    let builder = UiBuilder::new()
        .scope_id(Id::unique("text of a thread").with(thread.page))
        .max_rect(rect);
    ui.scope_builder(builder, |ui| {
        scroll::show(ui, steps, |ui| {
            // The distances of the page
            ui.add_space(12.0);
            for message in thread.messages() {
                Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let text = theme::text(message.text, TEXT, NORMAL, Color32::WHITE);
                    // As in a web view, the user may want to copy a part
                    ui.add(Label::new(text).selectable(true));
                    ui.add_space(8.0);
                    message_line::show(ui, &message);
                });
                ui.add_space(20.0);
            }
            ui.add_space(24.0);
        });
    });
}
