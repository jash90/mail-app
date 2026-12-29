//! The slow work around the language model, away from the thread that draws.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod native;

use mail_app_core::{Effect, Event};
use mail_kernel::model::ModelFile;
use std::path::Path;

/// Runs the effects of the app that concern the model.
pub trait ModelWorker {
    /// Never waits. Gets every effect but `OpenUrl`, in the order the app gave
    /// them. `CheckModel` always has to be answered: the Summary tab waits for it.
    fn run(&mut self, effect: Effect);

    /// What has happened since the last frame. Anything new requests a repaint.
    fn take_events(&mut self) -> Vec<Event>;
}

/// The worker of this platform. Dropping it ends its work.
pub fn start(data_dir: &Path, model: ModelFile, ctx: &egui::Context) -> Box<dyn ModelWorker> {
    #[cfg(target_arch = "wasm32")]
    return Box::new(browser::BrowserWorker::new(data_dir, model, ctx));
    #[cfg(not(target_arch = "wasm32"))]
    Box::new(native::NativeWorker::new(data_dir, model, ctx))
}
