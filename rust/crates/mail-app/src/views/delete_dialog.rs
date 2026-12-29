//! Asks before the model is deleted.

use super::text_button::{self, Look};
use crate::theme::{self, BOLD, LG, NORMAL, RED_600, SM, ZINC_300, ZINC_800, ZINC_900};
use egui::{Color32, Context, Frame, Id, Label, Margin, Modal, Rect, Stroke, Ui, Vec2, vec2};

const TITLE: &str = "Usuń model";
const WIDTH: f32 = 320.0;
const GAP: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Cancel,
    Delete,
}

const CANCEL: Look = Look {
    size: SM,
    fill: ZINC_800,
    padding: Vec2::ZERO,
    radius: 22.0,
};
const DELETE: Look = Look {
    fill: RED_600,
    ..CANCEL
};

/// The answer in the frame in which it is given. Escape and Back are not
/// noticed here.
pub fn show(ctx: &Context, question: &str) -> Option<Answer> {
    let id = Id::unique("delete the model");
    let frame = Frame::new()
        .fill(ZINC_900)
        .stroke(Stroke::new(1.0, ZINC_800))
        .corner_radius(16)
        .inner_margin(Margin::same(20));
    let modal = Modal::new(id)
        .area(Modal::default_area(id).accessible_name(TITLE))
        .backdrop_color(Color32::from_black_alpha(160))
        .frame(frame)
        .show(ctx, |ui| {
            let width = WIDTH.min(ctx.content_rect().width() - 2.0 * 24.0);
            ui.set_width(width - 2.0 * 20.0);
            ui.add(Label::new(theme::text(TITLE, LG, BOLD, Color32::WHITE)));
            ui.add_space(8.0);
            ui.add(Label::new(theme::text(question, SM, NORMAL, ZINC_300)));
            ui.add_space(20.0);
            answers(ui)
        });
    let is_beside = modal.backdrop_response.clicked();
    modal.inner.or(is_beside.then_some(Answer::Cancel))
}

fn answers(ui: &mut Ui) -> Option<Answer> {
    let size = vec2((ui.available_width() - GAP) / 2.0, 44.0);
    let (_, row) = ui.allocate_space(vec2(ui.available_width(), size.y));
    let mut corner = row.min;
    let mut given = None;
    for (answer, word, look) in [
        (Answer::Cancel, "Anuluj", CANCEL),
        (Answer::Delete, "Usuń", DELETE),
    ] {
        let place = Rect::from_min_size(corner, size);
        corner.x += size.x + GAP;
        if text_button::show(ui, place, ui.scope_id().with(word), word, &look) {
            given = Some(answer);
        }
    }
    given
}
