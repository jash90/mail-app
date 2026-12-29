//! The thread that is read: its subject, and below it the page or the text.

use super::keys::Step;
use super::{IS_PHONE, no_thread, press, thread_failed, thread_header, thread_text};
use crate::overlay::{Page, Slot};
use crate::theme::ACCENT;
use egui::accesskit::Role;
use egui::{Id, Rect, Sense, Ui, UiBuilder};
use mail_app_core::{Intent, ShownThread, ThreadView};

/// A browser gives the keys that a page has no use for to nobody, so Escape
/// would no longer close a mail. There the user enters it with Tab.
const PAGE_KEEPS_ESCAPE: bool = cfg!(target_arch = "wasm32");

/// The thickness of the line above a mail that has the keyboard.
const MARK: f32 = 2.0;

/// Holds the page of the open thread. It is built once: another one would be
/// loaded again, and the reader would lose the place.
#[derive(Default)]
pub struct Thread {
    page: Option<(u64, Page)>,
    /// The thread that is about to be shown gets the keyboard.
    pub takes_keyboard: bool,
}

/// Stands for the mail among the controls of egui, so that Tab leads to it.
pub fn mail_id() -> Id {
    Id::unique("the mail in a thread")
}

impl Thread {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        thread: ThreadView<'_>,
        shows_pages: bool,
        steps: &[Step],
        intents: &mut Vec<Intent>,
    ) -> Option<Slot> {
        let builder = UiBuilder::new()
            .scope_id(Id::unique("thread"))
            .max_rect(rect);
        ui.scope_builder(builder, |ui| match thread {
            ThreadView::Closed => {
                self.forget();
                no_thread::show(ui, rect);
                None
            }
            ThreadView::Failed => {
                thread_failed::show(ui, rect, intents);
                None
            }
            ThreadView::Open(thread) => {
                let (header, body) = rect.split_top_bottom_at_y(rect.top() + thread_header::HEIGHT);
                thread_header::show(ui, header, thread.subject, intents);
                let is_opened = std::mem::take(&mut self.takes_keyboard);
                if shows_pages {
                    // The page scrolls itself, once it has the keyboard
                    let missed_key = !steps.is_empty();
                    let takes_it = missed_key || is_opened && !PAGE_KEEPS_ESCAPE;
                    return Some(Slot {
                        page: self.page_of(&thread),
                        rect: body,
                        has_keyboard: tab_stop(ui, body, takes_it),
                        missed_key,
                    });
                }
                tab_stop(ui, body, is_opened);
                thread_text::show(ui, body, &thread, steps);
                None
            }
        })
        .inner
    }

    /// The page of a closed thread may be large.
    pub fn forget(&mut self) {
        self.page = None;
    }

    fn page_of(&mut self, thread: &ShownThread<'_>) -> Page {
        match &self.page {
            Some((number, page)) if *number == thread.page => page.clone(),
            _ => {
                let messages: Vec<_> = thread.messages().collect();
                let page = Page::new(&messages);
                self.page = Some((thread.page, page.clone()));
                page
            }
        }
    }
}

/// A place for the keyboard on the mail. Returns whether it is there.
fn tab_stop(ui: &Ui, body: Rect, takes_keyboard: bool) -> bool {
    if IS_PHONE {
        return false;
    }
    let response = ui.interact(body, mail_id(), Sense::focusable_noninteractive());
    press::name(ui, &response, Role::Document, "Messages");
    if takes_keyboard {
        response.request_focus();
        // What had it before is painted already
        ui.request_repaint();
    }
    // Not `Response::has_focus`: where the page takes the keyboard away from the
    // whole window of egui, that would say no, and the page would get it again
    // and again
    let has_keyboard = ui.memory(|memory| memory.has_focus(response.id));
    if has_keyboard {
        // A ring would be covered by the page
        let mark = Rect::from_x_y_ranges(body.x_range(), body.top() - MARK..=body.top());
        ui.painter().rect_filled(mark, 0.0, ACCENT);
    }
    has_keyboard
}
