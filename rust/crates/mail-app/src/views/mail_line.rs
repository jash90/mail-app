//! A line of the list: one mail, or several of one sender.

use super::{finger, press};
use crate::theme::{
    self, BASE, BOLD, HOVERED, INDIGO_400, MEDIUM, NORMAL, SM, Size, XS, ZINC_300, ZINC_400,
    ZINC_800, ZINC_900,
};
use egui::accesskit::{Action, Role};
use egui::text::LayoutJob;
use egui::{Color32, Id, Pos2, Rect, Response, Sense, Ui, pos2, vec2};
use mail_app_core::Inbox;
use mail_kernel::mail_rows::MailRow;

/// A border of one point, then 56 points for the two lines of text.
pub const HEIGHT: f32 = 57.0;

const GAP: f32 = 8.0;

pub struct MailLine<'a> {
    pub sender: &'a str,
    pub subject: &'a str,
    pub time: &'a str,
    pub is_unread: bool,
    pub needs_user: bool,
    /// Below the line of its sender, which is not repeated.
    pub is_nested: bool,
    /// Its thread stands beside the list.
    pub is_open: bool,
    pub bundle: Option<Bundle>,
    /// Tab leads to one line only, the arrows to the others.
    pub is_tab_stop: bool,
}

/// What a line for several mails says more.
pub struct Bundle {
    pub count: usize,
    pub is_open: bool,
}

impl<'a> MailLine<'a> {
    /// What stands in a row. A day is no line.
    pub fn of(row: &'a MailRow, inbox: &'a Inbox) -> Option<MailLine<'a>> {
        let (sender, time, needs_user, is_nested, bundle) = match row {
            MailRow::Day { .. } => return None,
            MailRow::Mail {
                name,
                time,
                needs_user,
                is_nested,
                ..
            } => (name, time, *needs_user, *is_nested, None),
            MailRow::Bundle {
                name,
                time,
                threads,
                is_open,
                ..
            } => {
                let count = threads.len();
                let is_open = *is_open;
                (name, time, false, false, Some(Bundle { count, is_open }))
            }
        };
        Some(MailLine {
            sender,
            subject: inbox.subject(row),
            time,
            is_unread: inbox.is_unread(row),
            needs_user,
            is_nested,
            is_open: false,
            bundle,
            is_tab_stop: false,
        })
    }

    pub fn show(&self, ui: &Ui, rect: Rect, id: Id) -> Response {
        let sense = if self.is_tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let response = press::sense_as(ui, rect, id, sense);
        press::name(ui, &response, Role::Button, &self.name());
        ui.accesskit_node_builder(id, |node| {
            node.add_action(Action::Focus);
            if let Some(bundle) = &self.bundle {
                node.set_expanded(bundle.is_open);
            }
        });
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect, &response);
        }
        response
    }

    fn name(&self) -> String {
        let MailLine {
            sender,
            subject,
            time,
            ..
        } = self;
        match &self.bundle {
            Some(Bundle { count, .. }) => format!("{sender}, {count}, {subject}, {time}"),
            None => format!("{sender}, {subject}, {time}"),
        }
    }

    fn paint(&self, ui: &Ui, rect: Rect, response: &Response) {
        let is_pointed = response.hovered() || response.is_pointer_button_down_on();
        let is_hovered = is_pointed && !finger::is_pointer(ui);
        let background = match (self.is_open, is_hovered) {
            (true, _) => Some(ZINC_900),
            (false, true) => Some(HOVERED),
            (false, false) => None,
        };
        if let Some(color) = background {
            ui.painter().rect_filled(rect, 0.0, color);
        }
        let border = rect.with_max_y(rect.top() + 1.0);
        ui.painter().rect_filled(border, 0.0, ZINC_900);

        let indent = if self.is_nested { 36.0 } else { 20.0 };
        let left = rect.left() + indent;
        let right = rect.right() - 20.0;
        let mut top = border.bottom() + 6.0;
        if self.is_nested {
            // In the middle, because the subject is all there is
            top = border.bottom() + (HEIGHT - 1.0 - SM.1) / 2.0;
        } else {
            self.paint_sender(ui, pos2(left, top), right);
            top += BASE.1;
        }
        let is_white = self.is_nested && self.is_unread;
        let color = if is_white { Color32::WHITE } else { ZINC_400 };
        let subject = theme::text(self.subject, SM, NORMAL, color);
        paint(ui, pos2(left, top), subject, right - left);
        let ring = rect.with_min_y(border.bottom()).shrink(2.0);
        press::ring_within(ui, response, ring, 6.0);
    }

    /// The first line: the sender, how many mails there are, and the time at
    /// the right. The sender gets what the others leave.
    fn paint_sender(&self, ui: &Ui, start: Pos2, right: f32) {
        let painter = ui.painter();
        let middle = |size: Size| start.y + (BASE.1 - size.1) / 2.0;
        let mut left = start.x;
        if self.needs_user {
            let center = pos2(left + 4.0, start.y + BASE.1 / 2.0);
            painter.circle_filled(center, 4.0, INDIGO_400);
            left += 8.0 + GAP;
        }
        let time = painter.layout_job(theme::text(self.time, XS, NORMAL, ZINC_400));
        let time_left = right - time.size().x;
        let badge = self.bundle.as_ref().map(|bundle| {
            let count = bundle.count.to_string();
            painter.layout_job(theme::text(count, XS, BOLD, Color32::WHITE))
        });
        let badge_width = badge
            .as_ref()
            .map_or(0.0, |it| it.size().x + 2.0 * 8.0 + GAP);

        let (weight, color) = if self.is_unread || self.needs_user {
            (BOLD, Color32::WHITE)
        } else {
            (MEDIUM, ZINC_300)
        };
        let sender = theme::text(self.sender, BASE, weight, color);
        let room = time_left - GAP - badge_width - left;
        left += paint(ui, pos2(left, start.y), sender, room) + GAP;
        if let Some(count) = badge {
            let size = vec2(badge_width - GAP, XS.1);
            let place = Rect::from_min_size(pos2(left, middle(XS)), size);
            painter.rect_filled(place, XS.1 / 2.0, ZINC_800);
            painter.galley(place.min + vec2(8.0, 0.0), count, Color32::WHITE);
        }
        painter.galley(pos2(time_left, middle(XS)), time, Color32::WHITE);
    }
}

/// Paints one line of text and returns how wide it is.
fn paint(ui: &Ui, start: Pos2, text: LayoutJob, room: f32) -> f32 {
    let galley = ui.painter().layout_job(theme::one_line(text, room));
    let width = galley.size().x;
    ui.painter().galley(start, galley, Color32::WHITE);
    width
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Shape;
    use egui_kittest::Harness;

    /// Nothing asks the user yet, so the window never shows this.
    #[test]
    fn a_mail_that_needs_the_user_has_a_dot_before_its_sender() {
        let line = |ui: &mut Ui| {
            let line = MailLine {
                sender: "Anna",
                subject: "Kino?",
                time: "13:10",
                is_unread: false,
                needs_user: true,
                is_nested: false,
                is_open: false,
                bundle: None,
                is_tab_stop: true,
            };
            let rect = Rect::from_min_size(Pos2::ZERO, vec2(400.0, HEIGHT));
            line.show(ui, rect, ui.scope_id().with("line"));
        };
        let harness = Harness::new_ui(line);
        let shapes = harness.output().shapes.iter().map(|it| &it.shape);
        let dot = shapes.clone().find_map(|shape| match shape {
            Shape::Circle(circle) => Some((circle.center, circle.radius, circle.fill)),
            _ => None,
        });
        assert_eq!(dot, Some((pos2(24.0, 19.0), 4.0, INDIGO_400)));
        let sender = shapes.into_iter().find_map(|shape| match shape {
            Shape::Text(text) if text.galley.text() == "Anna" => Some(text),
            _ => None,
        });
        let sender = sender.expect("the sender");
        assert_eq!(sender.pos, pos2(36.0, 7.0));
        assert_eq!(sender.galley.job.sections[0].format.color, Color32::WHITE);
    }
}
