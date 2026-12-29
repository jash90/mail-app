//! Reading a thread.

mod support;

use jiff::ToSpan;
use mail_app_core::{App, Effect, Event, Intent, Mailbox, ShownThread, Tab, ThreadView, models};
use mail_kernel::types::{Body, Message, Participant, Thread};
use support::*;

fn open(app: &mut App, name: &str) -> Vec<Effect> {
    app.handle(Intent::OpenThread(format!("acc_{name}")), &clock())
}

fn shown_thread(app: &App) -> ShownThread<'_> {
    match app.thread() {
        ThreadView::Open(thread) => thread,
        other => panic!("{other:?}"),
    }
}

/// A mailbox with a talk of three messages, given in the wrong order.
fn with_a_talk() -> App {
    let talk = thread("talk", 5);
    let now = clock().now;
    let from = |email: &str, message: Message| Message {
        from: Participant {
            name: None,
            email: email.into(),
        },
        ..message
    };
    let messages = vec![
        from(
            "ola@example.com",
            message(&talk, "third", now - 5.minutes()),
        ),
        from("Jan@Example.com", message(&talk, "second", now - 3.hours())),
        from("ola@example.com", message(&talk, "first", now - 50.hours())),
    ];
    let mut mailbox = mailbox(vec![talk, thread("other", 1)]);
    mailbox.messages.insert("acc_talk".into(), messages);
    App::new(mailbox, models::DEFAULT_MODEL, &clock()).0
}

#[test]
fn it_shows_the_messages_the_oldest_first() {
    let mut app = with_a_talk();
    assert!(matches!(app.thread(), ThreadView::Closed));
    assert_eq!(open(&mut app, "talk"), []);

    let thread = shown_thread(&app);
    assert_eq!(thread.id, "acc_talk");
    assert_eq!(thread.subject, "Subject of talk");
    let messages: Vec<_> = thread
        .messages()
        .map(|it| (it.html, it.text, it.is_mine, it.sent))
        .collect();
    assert_eq!(
        messages,
        [
            ("<p>HTML of first</p>", "Text of first", false, "2d ago"),
            ("<p>HTML of second</p>", "Text of second", true, "3h ago"),
            ("<p>HTML of third</p>", "Text of third", false, "5m ago"),
        ]
    );

    assert_eq!(app.handle(Intent::CloseThread, &clock()), []);
    assert!(matches!(app.thread(), ThreadView::Closed));
}

#[test]
fn letters_of_an_address_do_not_tell_who_wrote_it() {
    for (user, sender, is_mine) in [
        ("jan@example.com", "jan@example.com", true),
        ("Jan@Example.com", "jan@example.COM", true),
        ("jan@example.com", "ola@example.com", false),
        // Nobody is known
        ("", "", false),
    ] {
        let mail = thread("a", 1);
        let mut mailbox = mailbox(vec![mail.clone()]);
        mailbox.user.email = user.into();
        let messages = mailbox.messages.get_mut(&mail.id).unwrap();
        messages[0].from.email = sender.into();
        let mut app = App::new(mailbox, models::DEFAULT_MODEL, &clock()).0;
        open(&mut app, "a");
        let message = shown_thread(&app).messages().next().unwrap();
        assert_eq!(message.is_mine, is_mine, "{user:?} {sender:?}");
    }
}

#[test]
fn a_message_brings_its_badges() {
    let of = |name: &str, is_newsletter, is_auto_reply| {
        let thread = thread(name, 1);
        let message = Message {
            is_newsletter,
            is_auto_reply,
            ..message(&thread, name, thread.last_message_at)
        };
        (thread, message)
    };
    let mails = [of("news", true, false), of("robot", false, true)];
    let mailbox = Mailbox {
        messages: mails
            .iter()
            .map(|(thread, message)| (thread.id.clone(), vec![message.clone()]))
            .collect(),
        ..mailbox(mails.iter().map(|(thread, _)| thread.clone()).collect())
    };
    let mut app = App::new(mailbox, models::DEFAULT_MODEL, &clock()).0;
    for (name, badges) in [("news", (true, false)), ("robot", (false, true))] {
        open(&mut app, name);
        let message = shown_thread(&app).messages().next().unwrap();
        assert_eq!((message.is_newsletter, message.is_auto_reply), badges);
    }
}

/// Without a web view only the text of a mail can be shown, and many mails
/// have none.
#[test]
fn the_preview_stands_in_for_a_missing_text() {
    let mail = thread("html", 1);
    let mut mailbox = mailbox(vec![mail.clone()]);
    mailbox.messages.insert(
        mail.id.clone(),
        vec![Message {
            body: Body {
                text: "\r\n".into(),
                html: "<p>Hej</p>".into(),
            },
            ..message(&mail, "html", mail.last_message_at)
        }],
    );
    let mut app = App::new(mailbox, models::DEFAULT_MODEL, &clock()).0;
    open(&mut app, "html");
    let message = shown_thread(&app).messages().next().unwrap();
    assert_eq!(message.text, "Snippet of html");
}

#[test]
fn opening_marks_it_as_read_at_once() {
    let mut app = with_a_talk();
    let unread = |app: &App| -> Vec<bool> {
        let inbox = app.inbox();
        inbox.rows().iter().map(|it| inbox.is_unread(it)).collect()
    };
    assert_eq!(unread(&app), [false, true, true]);
    open(&mut app, "talk");
    assert_eq!(unread(&app), [false, true, false]);
}

#[test]
fn an_unknown_thread_fails_and_can_be_left() {
    let mut app = with_a_talk();
    assert_eq!(open(&mut app, "gone"), []);
    assert!(matches!(app.thread(), ThreadView::Failed));
    assert_eq!(app.back(), Some(Intent::CloseThread));
    app.handle(Intent::CloseThread, &clock());
    assert!(matches!(app.thread(), ThreadView::Closed));

    // From a failure straight to a thread, and back again
    open(&mut app, "gone");
    open(&mut app, "talk");
    assert_eq!(shown_thread(&app).id, "acc_talk");
    open(&mut app, "gone");
    assert!(matches!(app.thread(), ThreadView::Failed));
}

/// It is not in the list, but nobody would call it unknown.
#[test]
fn a_thread_outside_the_inbox_opens_too() {
    let archived = Thread {
        is_archived: true,
        ..thread("archived", 1)
    };
    let mut app = app(vec![thread("a", 2), archived]);
    open(&mut app, "archived");
    assert_eq!(shown_thread(&app).subject, "Subject of archived");
    assert_eq!(shown_thread(&app).messages().count(), 1);
}

#[test]
fn a_thread_without_messages_is_empty() {
    let mut mailbox = mailbox(vec![thread("a", 1)]);
    mailbox.messages.clear();
    let mut app = App::new(mailbox, models::DEFAULT_MODEL, &clock()).0;
    open(&mut app, "a");
    assert_eq!(shown_thread(&app).messages().count(), 0);
}

#[test]
fn the_page_changes_with_the_thread_and_with_nothing_else() {
    let mut app = with_a_talk();
    open(&mut app, "talk");
    let first = shown_thread(&app).page;

    // The place the user has read up to would be lost
    let tomorrow = later(&clock(), 24 * 60);
    open(&mut app, "talk");
    app.tick(&tomorrow);
    app.handle(Intent::OpenThread("acc_talk".into()), &tomorrow);
    app.handle(Intent::SelectTab(Tab::Summary), &tomorrow);
    app.receive(Event::ModelChecked { installed: true }, &tomorrow);
    app.receive(
        Event::SummaryFinished {
            job: 1,
            result: Ok("Summary.".into()),
        },
        &tomorrow,
    );
    app.handle(Intent::SelectTab(Tab::Inbox), &tomorrow);
    app.handle(Intent::OpenLink("https://example.com".into()), &tomorrow);
    assert_eq!(shown_thread(&app).page, first);
    assert_eq!(shown_thread(&app).messages().last().unwrap().sent, "5m ago");

    open(&mut app, "other");
    let second = shown_thread(&app).page;
    assert_ne!(second, first);

    // The times on the page are those of the moment it was opened
    app.handle(Intent::OpenThread("acc_talk".into()), &tomorrow);
    let third = shown_thread(&app).page;
    assert!(third != first && third != second);
    assert_eq!(shown_thread(&app).messages().last().unwrap().sent, "1d ago");

    app.handle(Intent::CloseThread, &tomorrow);
    app.handle(Intent::OpenThread("acc_talk".into()), &tomorrow);
    assert!(![first, second, third].contains(&shown_thread(&app).page));
}

#[test]
fn only_allowed_links_open() {
    let mut app = with_a_talk();
    for (link, effects) in [
        (
            "https://example.com/?a=1",
            vec![Effect::OpenUrl("https://example.com/?a=1".into())],
        ),
        (
            "mailto:ola@example.com",
            vec![Effect::OpenUrl("mailto:ola@example.com".into())],
        ),
        // As Chromium hands it over
        (
            "tel:+48 22 123",
            vec![Effect::OpenUrl("tel:+48%2022%20123".into())],
        ),
        ("javascript:alert(1)", vec![]),
        ("file:///etc/passwd", vec![]),
        ("intent://x", vec![]),
        ("", vec![]),
    ] {
        assert_eq!(app.handle(Intent::OpenLink(link.into()), &clock()), effects);
    }
}

#[test]
fn back_leaves_the_thread_then_the_tab_then_the_app() {
    let mut app = with_a_talk();
    assert_eq!(app.tab(), Tab::Inbox);
    assert_eq!(app.back(), None);
    open(&mut app, "talk");
    assert_eq!(app.back(), Some(Intent::CloseThread));

    // The thread waits in the Inbox while the other tab is open
    app.handle(Intent::SelectTab(Tab::Summary), &clock());
    assert_eq!(app.tab(), Tab::Summary);
    assert_eq!(app.back(), Some(Intent::SelectTab(Tab::Inbox)));
    app.handle(app.back().unwrap(), &clock());
    assert_eq!(app.tab(), Tab::Inbox);
    assert_eq!(shown_thread(&app).id, "acc_talk");
    app.handle(app.back().unwrap(), &clock());
    assert_eq!(app.back(), None);
}
