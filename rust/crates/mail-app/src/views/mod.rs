//! The screens. They show what the app holds and say what the user wants;
//! nothing here changes the app.

mod all_mail_bar;
mod day_heading;
mod delete_dialog;
mod finger;
mod heading;
mod inbox;
mod inbox_header;
mod keys;
mod list_walk;
mod mail_line;
mod mail_list;
mod message_line;
mod model_card;
mod model_section;
mod no_thread;
mod phase_banner;
mod press;
mod scroll;
mod spinner;
mod summary;
mod summary_card;
mod summary_header;
mod summary_status;
mod tab_bar;
mod text_button;
mod thread;
mod thread_failed;
mod thread_header;
mod thread_text;

use crate::overlay::Slot;
use crate::theme::ZINC_800;
use delete_dialog::Answer;
use egui::{Context, FocusDirection, Id, Key, Modifiers, Rangef, Rect, Ui};
use keys::Step;
use mail_app_core::{App, Intent, Tab, ThreadView};
use mail_list::MailList;
use thread::Thread;

pub use press::configure;

/// From this width on a thread stands beside the list.
const WIDE: f32 = 840.0;

const IS_PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// What the screens themselves remember between two frames.
#[derive(Default)]
pub struct Screens {
    list: MailList,
    thread: Thread,
    is_wide: bool,
    /// The question whether to delete the model is open.
    asks_to_delete: bool,
    /// What had the keyboard before the question, and gets it back.
    asked_from: Option<Id>,
}

/// The keys that walk or scroll, for the part of the window they are meant for.
#[derive(Default)]
struct Steps {
    column: Vec<Step>,
    thread: Vec<Step>,
}

impl Screens {
    /// Draws the window. Returns where the page of the open thread belongs, if
    /// the window can show pages.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        app: &App,
        shows_pages: bool,
        intents: &mut Vec<Intent>,
    ) -> Option<Slot> {
        self.return_keyboard(ui);
        let area = ui.max_rect();
        self.is_wide = area.width() >= WIDE;
        // It is looked for among all threads, so only once in a frame
        let thread = app.thread();
        let width = (area.width() * 0.36).round().clamp(340.0, 420.0);
        let (column, rest) = area.split_left_right_at_x(area.left() + width);
        let steps = self.steps(ui, app.tab(), thread, column.x_range());
        let slot = if self.is_wide {
            self.column(ui, column, app, thread, &steps.column, intents);
            let (line, rest) = rest.split_left_right_at_x(rest.left() + 1.0);
            // To the edges of the window, past what the system covers
            let line = Rect::from_x_y_ranges(line.x_range(), ui.viewport_rect().y_range());
            ui.painter().rect_filled(line, 0.0, ZINC_800);
            self.thread
                .show(ui, rest, thread, shows_pages, &steps.thread, intents)
        } else if matches!(thread, ThreadView::Closed) {
            self.thread.forget();
            self.column(ui, area, app, thread, &steps.column, intents);
            None
        } else {
            self.thread
                .show(ui, area, thread, shows_pages, &steps.thread, intents)
        };

        self.ask_to_delete(ui, app, intents);
        if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
            // Unlike Back it leaves the tab as it is
            if !self.close_question() && is_reading(app) {
                intents.push(Intent::CloseThread);
            }
        }
        slot
    }

    /// What Back does: it closes what is on top. `None` when the window has
    /// nothing to close, or when it just closed something of its own.
    pub fn back(&mut self, app: &App) -> Option<Intent> {
        if self.close_question() {
            return None;
        }
        if self.is_covered(app) {
            return Some(Intent::CloseThread);
        }
        app.back()
    }

    pub fn can_go_back(&self, app: &App) -> bool {
        // On iOS Back is the swipe from the edge, which never changes the tab
        if cfg!(target_os = "ios") {
            return self.is_covered(app);
        }
        self.asks_to_delete || self.is_covered(app) || app.back().is_some()
    }

    /// On a phone a thread covers the tabs, whichever is selected.
    fn is_covered(&self, app: &App) -> bool {
        !self.is_wide && is_reading(app)
    }

    /// To be told after the app has opened a thread. Who opened it from the
    /// keyboard goes on in it.
    pub fn thread_opened(&mut self) {
        self.thread.takes_keyboard = self.list.is_opened_by_key();
    }

    /// To be told after the app has closed a thread.
    pub fn thread_closed(&mut self) {
        self.list.thread_closed();
    }

    /// To be told before a frame when the user walked out of a mail with Tab.
    pub fn mail_left(&mut self, ctx: &Context, direction: FocusDirection) {
        ctx.memory_mut(|memory| {
            memory.request_focus(thread::mail_id());
            memory.move_focus(direction);
        });
        // At the end of the window it goes on at the beginning, a frame later
        ctx.request_repaint();
    }

    /// The part of the window that has the keyboard gets them, and if none has
    /// it an open thread. A text field would have to come before both.
    fn steps(&self, ui: &Ui, tab: Tab, thread: ThreadView<'_>, column: Rangef) -> Steps {
        if self.asks_to_delete {
            return Steps::default();
        }
        let focused = ui.memory(|memory| memory.focused());
        let place = focused.and_then(|id| ui.read_response(id));
        let is_for_thread = match place {
            Some(place) if self.is_wide => !column.contains(place.rect.center().x),
            _ => !matches!(thread, ThreadView::Closed),
        };
        // The space bar presses what has the keyboard, and opens a line
        let turns_page = match focused {
            Some(id) => id == thread::mail_id(),
            None => is_for_thread || tab == Tab::Summary,
        };
        let steps = keys::take(ui, turns_page);
        let mut all = Steps::default();
        if is_for_thread {
            all.thread = steps;
        } else {
            all.column = steps;
        }
        all
    }

    /// Whether there was one.
    fn close_question(&mut self) -> bool {
        std::mem::take(&mut self.asks_to_delete)
    }

    /// The phone, or the left part of a wide window.
    fn column(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        app: &App,
        thread: ThreadView<'_>,
        steps: &[Step],
        intents: &mut Vec<Intent>,
    ) {
        let (tab, bar) = area.split_top_bottom_at_y(area.bottom() - tab_bar::HEIGHT);
        // To the edges of the window, past what the system covers
        let mut line = ui.viewport_rect().x_range();
        if self.is_wide {
            line.max = area.right();
        }
        // Before the list, which can be too long for a screen reader to walk through
        tab_bar::show(ui, bar, line, app.tab(), intents);
        match app.tab() {
            Tab::Inbox => {
                let inbox = app.inbox();
                inbox::show(ui, tab, &mut self.list, inbox, thread, steps, intents);
            }
            Tab::Summary => {
                if summary::show(ui, tab, app, steps, intents) && !self.asks_to_delete {
                    self.asks_to_delete = true;
                    self.asked_from = ui.memory(|memory| memory.focused());
                }
            }
        }
    }

    /// egui lets nothing behind a question have the keyboard, and that holds for
    /// one more frame after it was closed.
    fn return_keyboard(&mut self, ui: &Ui) {
        if self.asks_to_delete || self.asked_from.is_none() {
            return;
        }
        if ui.memory(|memory| memory.top_modal_layer().is_some()) {
            ui.request_repaint();
        } else if let Some(id) = self.asked_from.take() {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
    }

    fn ask_to_delete(&mut self, ui: &Ui, app: &App, intents: &mut Vec<Intent>) {
        if !self.asks_to_delete {
            return;
        }
        let answer = delete_dialog::show(ui, &app.model().delete_question());
        self.asks_to_delete = answer.is_none();
        if answer == Some(Answer::Delete) {
            intents.push(Intent::DeleteModel);
        }
    }
}

fn is_reading(app: &App) -> bool {
    !matches!(app.thread(), ThreadView::Closed)
}
