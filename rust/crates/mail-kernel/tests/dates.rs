//! Which habits a locale of the system stands for. The dates themselves are
//! compared with recorded ones in `mail-golden`.

use jiff::tz::TimeZone;
use mail_kernel::dates::{Clock, DateFormat, relative_date_coarse};

#[test]
fn a_locale_may_come_in_any_spelling() {
    for (locale, format) in [
        ("en-US", DateFormat::EnUs),
        ("en", DateFormat::EnUs),
        ("en_US.UTF-8", DateFormat::EnUs),
        ("en-Latn-US", DateFormat::EnUs),
        ("en-GB", DateFormat::EnGb),
        ("EN_gb", DateFormat::EnGb),
        ("pl-PL", DateFormat::Pl),
        ("pl_PL.UTF-8", DateFormat::Pl),
        ("pl", DateFormat::Pl),
        ("de-DE", DateFormat::De),
        ("de-AT", DateFormat::De),
        ("de_CH@euro", DateFormat::De),
    ] {
        assert_eq!(DateFormat::for_locale(locale), format, "{locale}");
    }
}

#[test]
fn an_unknown_locale_gets_the_date_nobody_mistakes() {
    for locale in [
        "", "C", "C.UTF-8", "POSIX", "fr-FR", "en-PL", "ja", "plx-PL",
    ] {
        assert_eq!(DateFormat::for_locale(locale), DateFormat::Iso, "{locale}");
    }
    let clock = Clock {
        now: "2026-12-28T08:00:00Z".parse().unwrap(),
        zone: TimeZone::UTC,
        format: DateFormat::Iso,
    };
    let at = "2026-01-05T08:00:00Z".parse().unwrap();
    assert_eq!(relative_date_coarse(at, &clock), "2026-01-05");
}
