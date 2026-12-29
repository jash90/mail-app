//! The demo mailbox of the app, at the moment it was recorded.

use mail_app_core::{Mailbox, demo_mailbox};
use mail_golden::Replay;
use mail_kernel::dates::{Clock, DateFormat};
use serde_json::json;

fn mailbox() -> Mailbox {
    demo_mailbox(&Clock {
        now: "2026-12-28T07:20:00Z".parse().unwrap(),
        zone: jiff::tz::TimeZone::get("Europe/Warsaw").unwrap(),
        format: DateFormat::Pl,
    })
}

#[test]
fn threads_are_as_recorded() {
    let threads = mailbox().threads;
    Replay::of("demo/threads.json", "mapGmailThreadToEmailThread").run(|case| {
        let id = case.text("thread");
        json!(threads.iter().find(|it| it.provider_thread_id == id))
    });
}

#[test]
fn messages_are_as_recorded() {
    let messages = mailbox().messages;
    Replay::of("demo/messages.json", "parseGmailMessage").run(|case| {
        let id = case.text("message");
        let mut all = messages.values().flatten();
        json!(all.find(|it| it.provider_message_id == id))
    });
}
