//! The time of the device.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use mail_kernel::dates::{Clock, DateFormat};
use std::sync::LazyLock;

/// The system starts an app anew when its language changes, or asks for it.
static FORMAT: LazyLock<DateFormat> = LazyLock::new(|| {
    let locale = sys_locale::get_locale();
    DateFormat::for_locale(&locale.unwrap_or_default())
});

pub fn system() -> Clock {
    Clock {
        now: Timestamp::now(),
        zone: TimeZone::system(),
        format: *FORMAT,
    }
}
