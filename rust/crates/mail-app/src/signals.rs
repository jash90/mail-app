//! What a platform and the window tell each other outside of a frame, from any
//! thread.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

static BACK: AtomicBool = AtomicBool::new(false);
static CAN_GO_BACK: AtomicBool = AtomicBool::new(false);
static IS_WORKING: AtomicBool = AtomicBool::new(false);
static CONTEXT: Mutex<Option<egui::Context>> = Mutex::new(None);

/// The platform's Back.
pub fn back() {
    BACK.store(true, Ordering::Release);
    let context = CONTEXT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(ctx) = &*context {
        ctx.request_repaint();
    }
}

/// Whether the window has something to close on Back. If not, Back belongs to
/// the system, which leaves the app.
pub fn can_go_back() -> bool {
    CAN_GO_BACK.load(Ordering::Acquire)
}

/// Whether the user waits for a download or for summaries. A phone that turns
/// its screen off stops both, so it leaves the screen on for that time.
pub fn is_working() -> bool {
    IS_WORKING.load(Ordering::Acquire)
}

pub(crate) fn connect(ctx: &egui::Context) {
    *CONTEXT.lock().unwrap_or_else(PoisonError::into_inner) = Some(ctx.clone());
}

pub(crate) fn take_back() -> bool {
    BACK.swap(false, Ordering::AcqRel)
}

pub(crate) fn set_can_go_back(can: bool) {
    CAN_GO_BACK.store(can, Ordering::Release);
}

pub(crate) fn set_is_working(is_working: bool) {
    IS_WORKING.store(is_working, Ordering::Release);
}
