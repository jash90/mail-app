//! The list of mail. Only the lines in sight are laid out, so its length does
//! not matter.

use super::mail_line::{self, Bundle, MailLine};
use super::{day_heading, scroll};
use egui::scroll_area::State;
use egui::{Id, PointerButton, Rect, ScrollArea, Ui, UiBuilder, vec2};
use mail_app_core::{Inbox, Intent};
use mail_kernel::mail_rows::MailRow;

/// Free space after the last line.
const BOTTOM: f32 = 16.0;

/// How far beyond the edges lines are laid out, so that Tab finds the next one
/// there: a day heading and a line.
const OUT_OF_SIGHT: f32 = day_heading::HEIGHT + mail_line::HEIGHT;

/// What the list remembers between two frames.
#[derive(Default)]
pub struct MailList {
    /// The line that had the keyboard.
    focused: Option<Id>,
    /// The line whose mail was opened from the keyboard.
    opened: Option<Id>,
    gets_keyboard_back: bool,
    /// How far egui has scrolled, and whether it still does.
    scrolled: Option<(Id, State)>,
    last_frame: u64,
    /// The press that goes on stopped the list, so it opens nothing.
    is_stopping: bool,
}

impl MailList {
    /// A thread was closed: who opened it from the keyboard goes on at its line.
    pub fn thread_closed(&mut self) {
        self.gets_keyboard_back = true;
    }

    /// `open` is the id of the thread that stands beside the list.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        inbox: &Inbox,
        open: Option<&str>,
        intents: &mut Vec<Intent>,
    ) {
        if ui.input(|input| input.pointer.any_pressed()) {
            self.is_stopping = self.is_moving();
        }
        self.follow_keyboard(ui);
        let builder = UiBuilder::new()
            .scope_id(Id::unique("list of mail"))
            .max_rect(rect);
        let shown = ui.scope_builder(builder, |ui| {
            self.area(ui).show_viewport(ui, |ui, viewport| {
                self.lines(ui, viewport, inbox, open, intents);
            })
        });
        self.scrolled = Some((shown.inner.id, shown.inner.state));
    }

    fn lines(
        &mut self,
        ui: &mut Ui,
        viewport: Rect,
        inbox: &Inbox,
        open: Option<&str>,
        intents: &mut Vec<Intent>,
    ) {
        let rows = inbox.rows();
        ui.set_height(rows.iter().map(height).sum::<f32>() + BOTTOM);
        let laid_out = viewport.expand2(vec2(0.0, OUT_OF_SIGHT));
        let start = ui.max_rect();
        let mut top = 0.0;
        for row in rows {
            let bottom = top + height(row);
            if top < laid_out.bottom() && bottom > laid_out.top() {
                let range = start.top() + top..=start.top() + bottom;
                let place = Rect::from_x_y_ranges(start.x_range(), range);
                self.row(ui, place, inbox, row, open, intents);
            }
            top = bottom;
        }
    }

    /// A list that was left while it moved would go on when it is back.
    fn area(&mut self, ui: &Ui) -> ScrollArea {
        let area = scroll::area(ui);
        let frame = ui.cumulative_frame_nr();
        let was_away = frame > self.last_frame + 1;
        self.last_frame = frame;
        match self.scrolled {
            Some((id, state)) if was_away && self.is_moving() => {
                State::default().store(ui, id);
                area.vertical_scroll_offset(state.clamped_offset().y)
            }
            _ => area,
        }
    }

    fn is_moving(&self) -> bool {
        let state = self.scrolled.map(|(_, state)| state);
        state.is_some_and(|state| state.velocity().y != 0.0)
    }

    fn row(
        &mut self,
        ui: &Ui,
        place: Rect,
        inbox: &Inbox,
        row: &MailRow,
        open: Option<&str>,
        intents: &mut Vec<Intent>,
    ) {
        let (key, name, time) = match row {
            MailRow::Day { key, label } => {
                return day_heading::show(ui, place, ui.scope_id().with(key), label);
            }
            MailRow::Mail {
                key, name, time, ..
            }
            | MailRow::Bundle {
                key, name, time, ..
            } => (key, name, time),
        };
        let mut line = MailLine {
            sender: name,
            subject: inbox.subject(row),
            time,
            is_unread: inbox.is_unread(row),
            needs_user: false,
            is_nested: false,
            is_open: open == Some(key),
            bundle: None,
        };
        match row {
            MailRow::Mail {
                needs_user,
                is_nested,
                ..
            } => {
                line.needs_user = *needs_user;
                line.is_nested = *is_nested;
            }
            MailRow::Bundle {
                threads, is_open, ..
            } => {
                let count = threads.len();
                let is_open = *is_open;
                line.bundle = Some(Bundle { count, is_open });
            }
            MailRow::Day { .. } => {}
        }
        let id = ui.scope_id().with(key);
        let response = line.show(ui, place, id);
        if response.has_focus() && self.focused != Some(id) {
            self.focused = Some(id);
            response.scroll_to_me(None);
        }
        let only_stops = self.is_stopping && response.clicked_by(PointerButton::Primary);
        if !response.clicked() || only_stops {
            return;
        }
        if line.bundle.is_some() {
            intents.push(Intent::ToggleBundle(key.clone()));
        } else {
            self.opened = response.has_focus().then_some(id);
            intents.push(Intent::OpenThread(key.clone()));
        }
    }

    fn follow_keyboard(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.gets_keyboard_back)
            && let Some(id) = self.opened.take()
        {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        // It went elsewhere. When it comes back, the line has to be in sight again
        if ui.memory(|memory| memory.focused()) != self.focused {
            self.focused = None;
        }
    }
}

fn height(row: &MailRow) -> f32 {
    match row {
        MailRow::Day { .. } => day_heading::HEIGHT,
        MailRow::Mail { .. } | MailRow::Bundle { .. } => mail_line::HEIGHT,
    }
}
