//! Mail and a runtime for the tests. The model answers what a test says.

// Every test file uses another part of it
#![allow(dead_code)]

use jiff::{Timestamp, ToSpan};
use mail_app_core::{App, Effect, Event, Intent, Mailbox, SummaryState, Tab, models};
use mail_kernel::dates::{Clock, DateFormat};
use mail_kernel::types::{Body, Message, MessageHeaders, Participant, Thread};
use std::collections::HashMap;

pub const USER: &str = "jan@example.com";

/// Monday, 28 December 2026, 08:20 in Warsaw.
pub fn clock() -> Clock {
    clock_at("2026-12-28T07:20:00Z")
}

pub fn clock_at(now: &str) -> Clock {
    Clock {
        now: now.parse().unwrap(),
        zone: jiff::tz::TimeZone::get("Europe/Warsaw").unwrap(),
        format: DateFormat::Pl,
    }
}

pub fn later(clock: &Clock, minutes: i64) -> Clock {
    Clock {
        now: clock.now + minutes.minutes(),
        ..clock.clone()
    }
}

pub fn person(name: &str) -> Participant {
    Participant {
        name: Some(name.to_owned()),
        email: format!("{}@example.com", name.to_lowercase()),
    }
}

/// An unread mail in the inbox from this many minutes ago.
pub fn thread(name: &str, minutes: i64) -> Thread {
    let sent = clock().now - minutes.minutes();
    Thread {
        id: format!("acc_{name}"),
        account_id: "acc".into(),
        provider_thread_id: name.into(),
        subject: format!("Subject of {name}"),
        snippet: format!("Snippet of {name}"),
        participants: vec![person(name)],
        last_message_at: sent,
        message_count: 1,
        is_read: false,
        is_starred: false,
        is_archived: false,
        is_trashed: false,
        is_newsletter: false,
        is_auto_reply: false,
        label_ids: vec!["INBOX".into(), "UNREAD".into()],
        created_at: sent,
        updated_at: sent,
    }
}

pub fn message(thread: &Thread, name: &str, created_at: Timestamp) -> Message {
    Message {
        id: format!("acc_{name}"),
        account_id: "acc".into(),
        provider_message_id: name.into(),
        thread_id: thread.id.clone(),
        provider_thread_id: thread.provider_thread_id.clone(),
        subject: thread.subject.clone(),
        snippet: format!("Snippet of {name}"),
        from: thread.participants[0].clone(),
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        reply_to: None,
        body: Body {
            text: format!("Text of {name}"),
            html: format!("<p>HTML of {name}</p>"),
        },
        attachments: Vec::new(),
        headers: MessageHeaders::default(),
        size_estimate: 0,
        is_newsletter: false,
        is_auto_reply: false,
        created_at,
        updated_at: created_at,
    }
}

/// A mailbox in which every thread has one message.
pub fn mailbox(threads: Vec<Thread>) -> Mailbox {
    let messages: HashMap<String, Vec<Message>> = threads
        .iter()
        .map(|it| {
            let name = &it.provider_thread_id;
            (it.id.clone(), vec![message(it, name, it.last_message_at)])
        })
        .collect();
    Mailbox {
        user: Participant {
            name: Some("Jan".into()),
            email: USER.into(),
        },
        threads,
        messages,
    }
}

pub fn app(threads: Vec<Thread>) -> App {
    let (app, effects) = App::new(mailbox(threads), models::DEFAULT_MODEL, &clock());
    assert_eq!(effects, [Effect::CheckModel]);
    app
}

/// `count` unread mails named `m1`, `m2` and so on, the newest first.
pub fn unread(count: usize) -> Vec<Thread> {
    (1..=count)
        .map(|it| thread(&format!("m{it}"), it as i64))
        .collect()
}

/// An app with a model, before the Summary tab was ever open.
pub fn app_with_model(threads: Vec<Thread>) -> App {
    let mut app = app(threads);
    let effects = app.receive(Event::ModelChecked { installed: true }, &clock());
    assert_eq!(effects, []);
    app
}

/// An app in the middle of its first run, and the number of the first job.
pub fn running(threads: Vec<Thread>) -> (App, u64) {
    let mut app = app_with_model(threads);
    let job = job_in(&app.handle(Intent::SelectTab(Tab::Summary), &clock()));
    (app, job)
}

/// The number of the only job that the effects start. Nothing else may be in them.
pub fn job_in(effects: &[Effect]) -> u64 {
    match effects {
        [Effect::Summarize { job, .. }] => *job,
        other => panic!("one job expected, got {other:?}"),
    }
}

pub fn finish(app: &mut App, job: u64, text: &str) -> Vec<Effect> {
    let result = Ok(text.to_owned());
    app.receive(Event::SummaryFinished { job, result }, &clock())
}

pub fn fail(app: &mut App, job: u64, message: &str) -> Vec<Effect> {
    let result = Err(message.to_owned());
    app.receive(Event::SummaryFinished { job, result }, &clock())
}

/// Finishes jobs until the app wants no more. Returns the last effects.
pub fn finish_all(app: &mut App, mut job: u64) -> Vec<Effect> {
    loop {
        let effects = finish(app, job, "Done.");
        match effects.as_slice() {
            [Effect::Summarize { job: next, .. }] => job = *next,
            _ => return effects,
        }
    }
}

/// What the Summary tab shows, for example `m1: One.`, `m2 …` or `m3! Why`.
pub fn shown(app: &App) -> Vec<String> {
    let items = app.summaries().items().iter();
    items
        .map(|it| {
            let name = it.thread_id.trim_start_matches("acc_");
            match &it.state {
                SummaryState::Loading => format!("{name} …"),
                SummaryState::Ready(summary) => format!("{name}: {summary}"),
                SummaryState::Failed(message) => format!("{name}! {message}"),
            }
        })
        .collect()
}
