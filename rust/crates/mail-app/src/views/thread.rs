//! The thread that is read: its subject, and below it the page or the text.

use super::{no_thread, thread_failed, thread_header, thread_text};
use crate::overlay::{Page, Slot};
use egui::{Id, Rect, Ui, UiBuilder};
use mail_app_core::{Intent, ShownThread, ThreadView};

/// Holds the page of the open thread. It is built once: another one would be
/// loaded again, and the reader would lose the place.
#[derive(Default)]
pub struct Thread {
    page: Option<(u64, Page)>,
}

impl Thread {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        thread: ThreadView<'_>,
        shows_pages: bool,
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
                if shows_pages {
                    let page = self.page_of(&thread);
                    return Some(Slot { page, rect: body });
                }
                thread_text::show(ui, body, &thread);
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
