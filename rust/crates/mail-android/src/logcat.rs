//! Sends the log to logcat: `adb logcat -s Mail`.

use android_activity::ndk_sys::{__android_log_write, android_LogPriority};
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::ffi::CString;

struct Logcat;

pub fn init() {
    if log::set_logger(&Logcat).is_ok() {
        log::set_max_level(LevelFilter::Warn);
    }
}

impl Log for Logcat {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &Record<'_>) {
        let priority = match record.level() {
            Level::Error => android_LogPriority::ANDROID_LOG_ERROR,
            Level::Warn => android_LogPriority::ANDROID_LOG_WARN,
            Level::Info => android_LogPriority::ANDROID_LOG_INFO,
            Level::Debug => android_LogPriority::ANDROID_LOG_DEBUG,
            Level::Trace => android_LogPriority::ANDROID_LOG_VERBOSE,
        };
        let text = format!("{}: {}", record.target(), record.args()).replace('\0', "");
        if let Ok(text) = CString::new(text) {
            // SAFETY: both strings end with a zero and outlive the call.
            unsafe { __android_log_write(priority.0 as i32, c"Mail".as_ptr(), text.as_ptr()) };
        }
    }

    fn flush(&self) {}
}
