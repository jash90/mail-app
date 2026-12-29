//! The list of mail. Only the lines in sight are laid out, so its length does
//! not matter.

use super::keys::Step;
use super::mail_line::{self, MailLine};
use super::press::{self, HOLD};
use super::{day_heading, finger, list_walk, scroll};
use egui::accesskit::Action;
use egui::{Id, PointerButton, Rect, Response, Ui, UiBuilder, vec2};
use mail_app_core::{Inbox, Intent};
use mail_kernel::mail_rows::MailRow;

/// Free space after the last line.
const BOTTOM: f32 = 16.0;

/// How far beyond the edges lines are laid out, so that a screen reader finds
/// the next one there: a day heading and a line.
const OUT_OF_SIGHT: f32 = day_heading::HEIGHT + mail_line::HEIGHT;

/// What the list remembers between two frames.
#[derive(Default)]
pub struct MailList {
    /// The key of the line in use: it has the keyboard, or Tab leads to it.
    current: Option<String>,
    takes_keyboard: bool,
    /// The last mail was opened from the keyboard.
    is_opened_by_key: bool,
}

impl MailList {
    /// Whether the last mail was opened from the keyboard.
    pub fn is_opened_by_key(&self) -> bool {
        self.is_opened_by_key
    }

    /// A thread was closed: who opened it from the keyboard goes on at its line.
    pub fn thread_closed(&mut self) {
        self.takes_keyboard = std::mem::take(&mut self.is_opened_by_key);
    }

    /// `open` is the id of the thread that stands beside the list.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        inbox: &Inbox,
        open: Option<&str>,
        steps: &[Step],
        intents: &mut Vec<Intent>,
    ) {
        let builder = UiBuilder::new()
            .scope_id(Id::unique("list of mail"))
            .max_rect(rect);
        ui.scope_builder(builder, |ui| {
            scroll::show_viewport(ui, |ui, viewport| {
                self.lines(ui, viewport, inbox, open, steps, intents);
            });
        });
    }

    fn lines(
        &mut self,
        ui: &mut Ui,
        viewport: Rect,
        inbox: &Inbox,
        open: Option<&str>,
        steps: &[Step],
        intents: &mut Vec<Intent>,
    ) {
        let rows = inbox.rows();
        ui.set_height(rows.iter().map(list_walk::height).sum::<f32>() + BOTTOM);
        let is_moved = self.takes_keyboard || !steps.is_empty();
        let current = self.walk(ui, viewport, rows, steps);
        let laid_out = viewport.expand2(vec2(0.0, OUT_OF_SIGHT));
        let start = ui.max_rect();
        let mut top = 0.0;
        for (index, row) in rows.iter().enumerate() {
            let bottom = top + list_walk::height(row);
            let is_near = top < laid_out.bottom() && bottom > laid_out.top();
            // The line in use stays there when the wheel moves it out of sight
            let is_current = current == Some(index);
            if is_near || is_current {
                let range = start.top() + top..=start.top() + bottom;
                let place = Rect::from_x_y_ranges(start.x_range(), range);
                let key = list_walk::key(row);
                let id = line_id(ui, key);
                if let Some(line) = MailLine::of(row, inbox) {
                    let line = MailLine {
                        is_open: open == Some(key),
                        is_tab_stop: is_current || is_asked_for(ui, id),
                        ..line
                    };
                    let response = line.show(ui, place, id);
                    if press::gets_keyboard(ui, &response) || is_current && is_moved {
                        self.current = Some(key.to_owned());
                        ui.scroll_to_rect(with_neighbours(rows, index, place), None);
                    }
                    self.answer(ui, row, &response, intents);
                } else if let MailRow::Day { label, .. } = row {
                    day_heading::show(ui, place, id, label);
                }
            }
            top = bottom;
        }
    }

    /// Goes from the line in use to where the keys lead. Without one that is the
    /// first line in sight.
    fn walk(&mut self, ui: &Ui, view: Rect, rows: &[MailRow], steps: &[Step]) -> Option<usize> {
        let is_known = |row: &MailRow| self.current.as_deref() == Some(list_walk::key(row));
        let in_sight = || list_walk::first_in_sight(rows, view.top());
        let mut current = rows.iter().position(is_known).or_else(in_sight)?;

        let id = |index: usize| line_id(ui, list_walk::key(&rows[index]));
        let has_keyboard = ui.memory(|memory| memory.has_focus(id(current)));
        let steps = match steps {
            // The first arrow leads into the list
            [Step::Up | Step::Down, rest @ ..] if !has_keyboard => {
                self.takes_keyboard = true;
                rest
            }
            _ => steps,
        };
        let page = view.height() - mail_line::HEIGHT;
        for step in steps {
            current = list_walk::next(rows, current, *step, page);
            self.takes_keyboard = true;
        }
        if std::mem::take(&mut self.takes_keyboard) {
            ui.memory_mut(|memory| memory.request_focus(id(current)));
        }
        Some(current)
    }

    /// Opens what was pressed.
    fn answer(&mut self, ui: &Ui, row: &MailRow, response: &Response, intents: &mut Vec<Intent>) {
        // Holding a mail means something else, though nothing yet: in the current
        // app it asks what to do
        let is_finger = response.clicked_by(PointerButton::Primary) && finger::is_pointer(ui);
        let is_held = is_finger && press::duration(ui) >= HOLD;
        if is_held || !press::is_pressed(ui, response) {
            return;
        }
        let key = list_walk::key(row).to_owned();
        self.current = Some(key.clone());
        if let MailRow::Bundle { .. } = row {
            intents.push(Intent::ToggleBundle(key));
        } else {
            self.is_opened_by_key = response.has_focus();
            intents.push(Intent::OpenThread(key));
        }
    }
}

fn line_id(ui: &Ui, key: &str) -> Id {
    ui.scope_id().with(key)
}

/// Whether a screen reader wants the keyboard on this line, which gets it then.
/// egui does that by itself only where Tab leads to.
fn is_asked_for(ui: &Ui, id: Id) -> bool {
    let is_asked = ui.input(|input| input.has_accesskit_action_request(id, Action::Focus));
    if is_asked {
        ui.memory_mut(|memory| memory.request_focus(id));
    }
    is_asked
}

/// What comes into sight together with a line: the day above the first one of a
/// day, and the free space below the last one.
fn with_neighbours(rows: &[MailRow], index: usize, line: Rect) -> Rect {
    let mut rect = line;
    if index > 0 && !list_walk::is_line(&rows[index - 1]) {
        rect.min.y -= day_heading::HEIGHT;
    }
    if index + 1 == rows.len() {
        rect.max.y += BOTTOM;
    }
    rect
}
