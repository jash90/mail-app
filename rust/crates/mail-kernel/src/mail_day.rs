//! The days and times of the mail list.

use crate::dates::Clock;
use jiff::Timestamp;
use jiff::tz::TimeZone;

/// The local day as `YYYY-MM-DD`.
pub fn day_key(at: Timestamp, zone: &TimeZone) -> String {
    zone.to_datetime(at).date().to_string()
}

/// The heading of a day: "Today", "Yesterday", "Sat 26 Dec" or, in another
/// year, "Wed 31 Dec 2025". English in every locale.
pub fn format_mail_day(at: Timestamp, clock: &Clock) -> String {
    let day = clock.zone.to_datetime(at).date();
    let today = clock.zone.to_datetime(clock.now).date();
    if day == today {
        return "Today".into();
    }
    if today.yesterday().is_ok_and(|yesterday| day == yesterday) {
        return "Yesterday".into();
    }
    let is_this_year = day.year() == today.year();
    let format = if is_this_year {
        "%a %-d %b"
    } else {
        "%a %-d %b %Y"
    };
    day.strftime(format).to_string()
}

/// The local time as `HH:MM`.
pub fn format_mail_time(at: Timestamp, zone: &TimeZone) -> String {
    zone.to_datetime(at).strftime("%H:%M").to_string()
}
