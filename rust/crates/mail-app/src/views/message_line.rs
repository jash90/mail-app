//! The line below a message: what kind of mail it is and when it was sent.

use crate::theme::{
    self, AMBER_300, AMBER_900, GRAY_400, INDIGO_200, INDIGO_300, INDIGO_900, NORMAL, SEMIBOLD,
    Size, XS,
};
use egui::{Align, Color32, Frame, Label, Layout, Margin, Ui, vec2};
use mail_kernel::html::PageMessage;

const BADGE: Size = Size(9.0, 13.0);
const HEIGHT: f32 = BADGE.1 + 2.0 * 2.0;

pub fn show(ui: &mut Ui, message: &PageMessage<'_>) {
    // The user's own mail has it at the right, where the first one is the last
    let (layout, color) = if message.is_mine {
        (Layout::right_to_left(Align::Center), INDIGO_200)
    } else {
        (Layout::left_to_right(Align::Center), GRAY_400)
    };
    let newsletter = message
        .is_newsletter
        .then_some(("Newsletter", INDIGO_300, INDIGO_900));
    let auto_reply = message
        .is_auto_reply
        .then_some(("Auto-reply", AMBER_300, AMBER_900));
    let sent = |ui: &mut Ui| {
        ui.add(Label::new(theme::text(message.sent, XS, NORMAL, color)));
    };
    let size = vec2(ui.available_width(), HEIGHT);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let mut badges = [newsletter, auto_reply];
        if message.is_mine {
            sent(ui);
            badges.reverse();
        }
        for (text, color, background) in badges.into_iter().flatten() {
            badge(ui, text, color, background);
        }
        if !message.is_mine {
            sent(ui);
        }
    });
}

fn badge(ui: &mut Ui, text: &str, color: Color32, background: Color32) {
    Frame::new()
        .fill(background.gamma_multiply(0.6))
        .corner_radius(4)
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.add(Label::new(theme::text(text, BADGE, SEMIBOLD, color)));
        });
}
