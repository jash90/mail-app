//! Stand-in for mail-llm on threads of its own: there is no model yet.

use super::ModelWorker;
use mail_app_core::{Effect, Event};
use mail_kernel::model::ModelFile;
use std::path::Path;

pub struct NativeWorker(Vec<Event>);

impl NativeWorker {
    pub fn new(_: &Path, _: ModelFile, _: &egui::Context) -> NativeWorker {
        NativeWorker(Vec::new())
    }
}

impl ModelWorker for NativeWorker {
    fn run(&mut self, effect: Effect) {
        if effect == Effect::CheckModel {
            self.0.push(Event::ModelChecked { installed: false });
        }
    }

    fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.0)
    }
}
