//! What has happened, until the window looks at it.

use mail_app_core::Event;
use std::sync::{Mutex, PoisonError};

pub struct Outbox {
    events: Mutex<Vec<Event>>,
    ctx: egui::Context,
}

impl Outbox {
    pub fn new(ctx: &egui::Context) -> Outbox {
        Outbox {
            events: Mutex::default(),
            ctx: ctx.clone(),
        }
    }

    /// A newer progress takes the place of the one before it: nobody takes the
    /// events while the app is in the background.
    pub fn send(&self, event: Event) {
        let is_progress = |it: &Event| matches!(it, Event::DownloadProgress { .. });
        let mut events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        match events.last_mut() {
            Some(last) if is_progress(last) && is_progress(&event) => *last = event,
            _ => events.push(event),
        }
        // The window must not have to wait for egui while it asks for the events.
        drop(events);
        self.ctx.request_repaint();
    }

    pub fn take(&self) -> Vec<Event> {
        std::mem::take(&mut *self.events.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
