//! The list of all mail.

mod support;

use mail_app_core::{App, Event, Intent, Tab};
use mail_kernel::dates::Clock;
use mail_kernel::mail_rows::MailRow;
use mail_kernel::types::Thread;
use support::*;

/// `= Today`, `m1`, `* m2 08:00 (2)` for a bundle and `> m2` for mail in it.
fn rows(app: &App) -> Vec<String> {
    let inbox = app.inbox();
    let name = |index: usize| inbox.threads()[index].provider_thread_id.as_str();
    let rows = inbox.rows().iter();
    rows.map(|row| match row {
        MailRow::Day { label, .. } => format!("= {label}"),
        MailRow::Mail {
            thread, is_nested, ..
        } => format!("{}{}", if *is_nested { "> " } else { "" }, name(*thread)),
        MailRow::Bundle { threads, time, .. } => {
            format!("* {} {time} ({})", name(threads[0]), threads.len())
        }
    })
    .collect()
}

fn from(sender: &str, name: &str, minutes: i64) -> Thread {
    Thread {
        participants: vec![person(sender)],
        ..thread(name, minutes)
    }
}

/// Three mails of Ola on one day make a bundle.
fn with_a_bundle() -> App {
    app(vec![
        from("Ola", "o1", 5),
        from("Piotr", "p1", 6),
        from("Ola", "o2", 7),
        from("Ola", "o3", 8),
    ])
}

fn bundle_key(app: &App) -> String {
    let mut rows = app.inbox().rows().iter();
    let key = rows.find_map(|row| match row {
        MailRow::Bundle { key, .. } => Some(key.clone()),
        _ => None,
    });
    key.expect("a bundle")
}

#[test]
fn it_holds_the_mail_of_the_inbox_and_starts_with_the_newest() {
    let app = app(vec![
        thread("old", 30),
        Thread {
            is_archived: true,
            ..thread("archived", 1)
        },
        Thread {
            is_trashed: true,
            ..thread("trashed", 2)
        },
        Thread {
            label_ids: vec!["SENT".into()],
            ..thread("sent", 3)
        },
        thread("new", 10),
        Thread {
            is_read: true,
            ..thread("read", 20)
        },
    ]);
    assert_eq!(rows(&app), ["= Today", "new", "read", "old"]);
    assert_eq!(app.inbox().total(), 3);
}

#[test]
fn an_empty_inbox_has_no_rows() {
    let app = app(Vec::new());
    assert!(app.inbox().rows().is_empty());
    assert_eq!(app.inbox().total(), 0);
}

#[test]
fn a_bundle_opens_and_closes() {
    let mut app = with_a_bundle();
    let closed = ["= Today", "* o1 08:15 (3)", "p1"];
    assert_eq!(rows(&app), closed);
    assert_eq!(app.inbox().total(), 4);

    let key = bundle_key(&app);
    let effects = app.handle(Intent::ToggleBundle(key.clone()), &clock());
    assert_eq!(effects, []);
    let open = ["= Today", "* o1 08:15 (3)", "> o1", "> o2", "> o3", "p1"];
    assert_eq!(rows(&app), open);

    app.handle(Intent::SelectTab(Tab::Summary), &clock());
    app.handle(Intent::SelectTab(Tab::Inbox), &clock());
    assert_eq!(rows(&app), open, "the tab keeps its state");

    app.handle(Intent::ToggleBundle(key), &clock());
    assert_eq!(rows(&app), closed);
}

#[test]
fn a_row_knows_its_subject_and_whether_it_is_unread() {
    let mut app = with_a_bundle();
    let of_rows = |app: &App| -> Vec<(String, bool)> {
        let inbox = app.inbox();
        let rows = inbox.rows().iter();
        rows.map(|row| (inbox.subject(row).to_owned(), inbox.is_unread(row)))
            .collect()
    };
    let expected = |bundle, mail| {
        [
            (String::new(), false),
            ("Subject of o1".to_owned(), bundle),
            ("Subject of p1".to_owned(), mail),
        ]
    };
    assert_eq!(of_rows(&app), expected(true, true));

    // A bundle stays bold as long as one of its mails is unread
    for (name, bundle) in [("o1", true), ("o2", true), ("o3", false)] {
        app.handle(Intent::OpenThread(format!("acc_{name}")), &clock());
        assert_eq!(of_rows(&app), expected(bundle, true), "{name}");
    }
    app.handle(Intent::OpenThread("acc_p1".into()), &clock());
    assert_eq!(of_rows(&app), expected(false, false));
}

/// Two lists that are in memory at the same time have different addresses.
fn is_rebuilt(app: &mut App, change: impl FnOnce(&mut App)) -> bool {
    let before = app.inbox().rows().as_ptr();
    change(app);
    app.inbox().rows().as_ptr() != before
}

#[test]
fn rows_are_built_again_only_when_they_would_change() {
    let mut app = with_a_bundle();
    let same_day = later(&clock(), 15 * 60);
    assert!(!is_rebuilt(&mut app, |app| {
        app.tick(&same_day);
        app.handle(Intent::OpenThread("acc_p1".into()), &same_day);
        app.handle(Intent::CloseThread, &same_day);
        app.handle(Intent::SelectTab(Tab::Summary), &same_day);
        app.receive(Event::ModelChecked { installed: true }, &same_day);
        finish(app, 1, "Summary.");
    }));

    let key = bundle_key(&app);
    assert!(is_rebuilt(&mut app, |app| {
        app.handle(Intent::ToggleBundle(key), &clock());
    }));
    let next_day = later(&clock(), 16 * 60);
    assert!(is_rebuilt(&mut app, |app| app.tick(&next_day)));
    assert!(!is_rebuilt(&mut app, |app| app.tick(&next_day)));
}

#[test]
fn a_new_day_changes_the_headings() {
    let mut app = app(vec![thread("a", 60), thread("b", 24 * 60)]);
    assert_eq!(rows(&app), ["= Today", "a", "= Yesterday", "b"]);

    app.tick(&clock_at("2026-12-28T22:59:59Z"));
    assert_eq!(rows(&app), ["= Today", "a", "= Yesterday", "b"]);
    app.tick(&clock_at("2026-12-28T23:00:00Z"));
    assert_eq!(rows(&app), ["= Yesterday", "a", "= Sun 27 Dec", "b"]);

    // An intent and an event bring the time along as well
    let new_year = clock_at("2027-01-01T08:00:00Z");
    app.handle(Intent::CloseThread, &new_year);
    assert_eq!(
        rows(&app),
        ["= Mon 28 Dec 2026", "a", "= Sun 27 Dec 2026", "b"]
    );
    app.receive(Event::DownloadCancelled, &clock());
    assert_eq!(rows(&app), ["= Today", "a", "= Yesterday", "b"]);
}

#[test]
fn another_time_zone_moves_the_mail() {
    let mut app = app(vec![thread("a", 60)]);
    let time = |app: &App| match &app.inbox().rows()[1] {
        MailRow::Mail { time, .. } => time.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(time(&app), "07:20");
    app.tick(&Clock {
        zone: jiff::tz::TimeZone::get("Asia/Tokyo").unwrap(),
        ..clock()
    });
    assert_eq!(time(&app), "15:20");
}
