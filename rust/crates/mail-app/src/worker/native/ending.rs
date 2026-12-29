//! How the thread ends when the window closes, and with it the program.
//!
//! llama.cpp crashes when the program exits while a model is at work, because
//! its exit handlers free the GPU. So quitting waits for the thread. But the
//! first time that an app on a Mac starts llama.cpp, the system compiles its
//! shaders, and nothing can cut that short. It took ten seconds on a busy M1
//! Pro, and the window would stay on the screen, frozen.

use std::sync::{Mutex, PoisonError};
use std::thread::{JoinHandle, sleep};
use std::time::{Duration, Instant};

/// A window that hangs for longer looks broken. A model that writes stops in
/// less, even on a very busy machine.
const PATIENCE: Duration = Duration::from_secs(1);

/// The threads that had no more time.
static LEFT_BEHIND: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());

/// Waits for a thread that was told to end. One that takes too long is left
/// alone, and if it is still at work when the program exits, the program ends
/// without the exit handlers.
pub fn wait_for(thread: JoinHandle<()>) {
    let start = Instant::now();
    while !thread.is_finished() {
        if start.elapsed() > PATIENCE {
            log::warn!("quitting without waiting any longer for the model");
            let mut threads = LEFT_BEHIND.lock().unwrap_or_else(PoisonError::into_inner);
            threads.push(thread);
            // SAFETY: the handler may run at any time and on any thread.
            unsafe { libc::atexit(skip_exit_handlers) };
            return;
        }
        sleep(Duration::from_millis(5));
    }
    let _ = thread.join();
}

/// The handler that was added last runs first, before those of llama.cpp.
extern "C" fn skip_exit_handlers() {
    let threads = LEFT_BEHIND.lock().unwrap_or_else(PoisonError::into_inner);
    if threads.iter().any(|it| !it.is_finished()) {
        // Not 0, or tests that fail and leave a thread behind would pass.
        // SAFETY: the process ends here, and none of its threads runs on.
        unsafe { libc::_exit(1) }
    }
}
