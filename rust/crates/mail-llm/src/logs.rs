//! llama.cpp says why something failed only in its log. This sends the log to
//! the `log` crate and keeps the first error for the message to the user.

use std::ffi::{CStr, c_char, c_void};
use std::sync::{Mutex, PoisonError};

use llama_cpp_sys_2 as sys;

static FIRST_ERROR: Mutex<Option<String>> = Mutex::new(None);

/// Forgets the error of an earlier call.
pub fn forget_error() {
    *FIRST_ERROR.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// The first error since [`forget_error`]. The later ones only repeat that it failed.
pub fn first_error() -> Option<String> {
    FIRST_ERROR
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// # Safety
///
/// No other thread may be inside llama.cpp.
pub unsafe fn capture() {
    // SAFETY: `receive` matches the callback type and ignores the data pointer.
    unsafe {
        sys::llama_log_set(Some(receive), std::ptr::null_mut());
        sys::ggml_log_set(Some(receive), std::ptr::null_mut());
    }
}

unsafe extern "C" fn receive(level: sys::ggml_log_level, text: *const c_char, _: *mut c_void) {
    // SAFETY: llama.cpp passes a C string that lives as long as this call.
    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    let text = text.trim_end();
    match level {
        sys::GGML_LOG_LEVEL_ERROR => {
            log::error!(target: "llama.cpp", "{text}");
            FIRST_ERROR
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get_or_insert_with(|| text.to_owned());
        }
        sys::GGML_LOG_LEVEL_WARN => log::warn!(target: "llama.cpp", "{text}"),
        _ => log::trace!(target: "llama.cpp", "{text}"),
    }
}
