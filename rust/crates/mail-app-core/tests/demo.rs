//! The demo mailbox. `mail-golden` compares it with the recordings.

mod support;

use jiff::ToSpan;
use jiff::tz::TimeZone;
use mail_app_core::{App, Intent, Mailbox, Tab, ThreadView, demo_mailbox, models};
use mail_kernel::dates::Clock;
use mail_kernel::mail_rows::MailRow;
use support::*;

fn labels(app: &App) -> Vec<&str> {
    let rows = app.inbox().rows().iter();
    rows.filter_map(|row| match row {
        MailRow::Day { label, .. } => Some(label.as_str()),
        _ => None,
    })
    .collect()
}

#[test]
fn it_is_a_whole_inbox() {
    let mailbox: Mailbox = demo_mailbox(&clock());
    assert_eq!(mailbox.user.email, "jan.kowalski@example.com");
    assert_eq!(mailbox.threads.len(), 35);
    assert_eq!(mailbox.messages.values().flatten().count(), 57);

    let (mut app, _) = App::new(mailbox, models::DEFAULT_MODEL, &clock());
    assert_eq!(app.inbox().total(), 33);
    assert_eq!(labels(&app)[..3], ["Today", "Yesterday", "Sat 26 Dec"]);
    let bundles = app.inbox().rows().iter();
    let bundles = bundles.filter(|it| matches!(it, MailRow::Bundle { .. }));
    assert_eq!(bundles.count(), 1);

    let ids: Vec<String> = app
        .inbox()
        .threads()
        .iter()
        .map(|it| it.id.clone())
        .collect();
    for id in ids {
        app.handle(Intent::OpenThread(id.clone()), &clock());
        let ThreadView::Open(thread) = app.thread() else {
            panic!("{id} does not open");
        };
        assert!(thread.messages().len() > 0, "{id}");
        for message in thread.messages() {
            assert!(!message.html.is_empty() && !message.text.is_empty(), "{id}");
        }
    }
}

#[test]
fn it_keeps_the_summaries_busy() {
    let (mut app, _) = App::new(demo_mailbox(&clock()), models::DEFAULT_MODEL, &clock());
    app.handle(Intent::SelectTab(Tab::Summary), &clock());
    let installed = mail_app_core::Event::ModelChecked { installed: true };
    app.receive(installed, &clock());
    assert_eq!(app.summaries().banner(), Some("Summarizing 1 of 9…"));
    let first = &app.summaries().items()[0];
    assert_eq!(first.sender, "Katarzyna Zielińska");
}

/// The rules of `threadTimestamps` in `golden/demo-source`.
#[test]
fn the_mail_is_fresh_on_every_day() {
    let start = clock().now;
    for (zone, hours) in [
        ("Europe/Warsaw", 0),
        ("Europe/Warsaw", 24 * 90),
        ("America/New_York", 24 * 365),
        ("Asia/Tokyo", 11),
        // Two minutes after midnight, and the hours when clocks change
        ("UTC", 16),
        ("Europe/Warsaw", 24 * 90 - 6),
    ] {
        let clock = Clock {
            now: start + i64::from(hours).hours(),
            zone: TimeZone::get(zone).unwrap(),
            ..clock()
        };
        let mailbox = demo_mailbox(&clock);
        let newest = mailbox.threads.iter().map(|it| it.last_message_at).max();
        assert!(newest.unwrap() <= clock.now - 2.minutes(), "{zone} {hours}");
        assert!(newest.unwrap() > clock.now - 24.hours(), "{zone} {hours}");
        for messages in mailbox.messages.values() {
            for pair in messages.windows(2) {
                let pause = pair[1].created_at.duration_since(pair[0].created_at);
                assert!(pause.as_secs() >= 180, "{zone} {hours}");
            }
        }
    }
}
