//! Dates relative to now, as the list and a thread show them.

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// How a full date is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateFormat {
    /// 1/5/2026
    EnUs,
    /// 05/01/2026
    EnGb,
    /// 5.01.2026
    Pl,
    /// 5.1.2026
    De,
    /// 2026-01-05, which nobody can mistake
    #[default]
    Iso,
}

impl DateFormat {
    /// The format for a locale such as `pl-PL`, `pl_PL.UTF-8` or `pl`.
    pub fn for_locale(locale: &str) -> DateFormat {
        let mut parts = locale.split(['-', '_', '.', '@']);
        let language = parts.next().unwrap_or_default().to_ascii_lowercase();
        // A script may stand before the region: `en-Latn-GB`
        let region = parts.find(|it| it.len() == 2).map(str::to_ascii_uppercase);
        match (language.as_str(), region.as_deref()) {
            ("en", None | Some("US")) => DateFormat::EnUs,
            ("en", Some("GB")) => DateFormat::EnGb,
            ("pl", _) => DateFormat::Pl,
            ("de", _) => DateFormat::De,
            _ => DateFormat::Iso,
        }
    }
}

/// The moment, the place and the habits that dates are shown for.
#[derive(Clone, Debug)]
pub struct Clock {
    pub now: Timestamp,
    pub zone: TimeZone,
    pub format: DateFormat,
}

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// "Today", "Yesterday", "3d ago" or the date. Counts periods of 24 hours, not
/// days of the calendar.
pub fn relative_date_coarse(at: Timestamp, clock: &Clock) -> String {
    match elapsed(at, clock) / DAY {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        days @ 2..7 => format!("{days}d ago"),
        _ => full_date(at, clock),
    }
}

/// "Just now", "5m ago", "2h ago", "3d ago" or the date.
pub fn relative_date_fine(at: Timestamp, clock: &Clock) -> String {
    match elapsed(at, clock) {
        ..MINUTE => "Just now".into(),
        ms @ ..HOUR => format!("{}m ago", ms / MINUTE),
        ms @ ..DAY => format!("{}h ago", ms / HOUR),
        ms if ms / DAY < 7 => format!("{}d ago", ms / DAY),
        _ => full_date(at, clock),
    }
}

/// Milliseconds since then. A mail from a clock that is ahead came just now.
fn elapsed(at: Timestamp, clock: &Clock) -> i64 {
    (clock.now.as_millisecond() - at.as_millisecond()).max(0)
}

fn full_date(at: Timestamp, clock: &Clock) -> String {
    let date = clock.zone.to_datetime(at).date();
    let (year, month, day) = (date.year(), date.month(), date.day());
    match clock.format {
        DateFormat::EnUs => format!("{month}/{day}/{year}"),
        DateFormat::EnGb => format!("{day:02}/{month:02}/{year}"),
        DateFormat::Pl => format!("{day}.{month:02}.{year}"),
        DateFormat::De => format!("{day}.{month}.{year}"),
        DateFormat::Iso => date.to_string(),
    }
}

/// "2d 3h", "5h 30m" or "45m".
pub fn format_duration(ms: i64) -> String {
    let minutes = ms / MINUTE;
    let hours = minutes / 60;
    let days = hours / 24;
    if days > 0 {
        format!("{days}d {}h", hours % 24)
    } else if hours > 0 {
        format!("{hours}h {}m", minutes % 60)
    } else {
        format!("{minutes}m")
    }
}
