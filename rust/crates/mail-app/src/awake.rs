//! Keeps a Mac from slowing the app down while the user waits for a download or
//! for summaries.
//!
//! App Nap takes the processor away from an app whose window is covered. On a
//! busy Mac nothing is left then, and a download stands still until the user
//! comes back to the window. A Mac that goes to sleep stops the work as well.

use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

/// The user finds it in the Activity Monitor and in `pmset -g assertions`.
const REASON: &str = "Mail is downloading or using its language model";

#[derive(Default)]
pub struct Awake(Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>);

impl Awake {
    /// Belongs in every frame.
    pub fn follow(&mut self, is_working: bool) {
        if is_working == self.0.is_some() {
            return;
        }
        let info = NSProcessInfo::processInfo();
        match self.0.take() {
            // SAFETY: the token came from `beginActivityWithOptions`.
            Some(activity) => unsafe { info.endActivity(&activity) },
            None => {
                let reason = NSString::from_str(REASON);
                let options = NSActivityOptions::UserInitiated;
                self.0 = Some(info.beginActivityWithOptions_reason(options, &reason));
            }
        }
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        self.follow(false);
    }
}
