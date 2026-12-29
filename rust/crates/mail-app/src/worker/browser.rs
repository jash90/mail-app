//! Stand-in for wllama behind JavaScript: there is no model yet.

use super::ModelWorker;
use mail_app_core::{Effect, Event};
use mail_kernel::model::ModelFile;
use std::path::Path;

pub struct BrowserWorker(Vec<Event>);

impl BrowserWorker {
    pub fn new(_: &Path, _: ModelFile, _: &egui::Context) -> BrowserWorker {
        BrowserWorker(Vec::new())
    }
}

impl ModelWorker for BrowserWorker {
    fn run(&mut self, effect: Effect) {
        if effect == Effect::CheckModel {
            self.0.push(Event::ModelChecked { installed: false });
        }
    }

    fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.0)
    }
}
