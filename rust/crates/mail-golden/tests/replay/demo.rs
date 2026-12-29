//! The whole demo mailbox, from the answers of the Gmail API to the rows.

use crate::rows_to_json;
use jiff::Timestamp;
use mail_golden::golden_dir;
use mail_kernel::gmail::{GmailMessage, GmailThread};
use mail_kernel::mail_rows::{RowOptions, build_mail_rows};
use mail_kernel::transform::{map_thread, parse_message};
use mail_kernel::types::Thread;
use serde::Deserialize;
use serde_json::json;
use std::sync::LazyLock;

pub const MAILBOX: &str = "demo/mailbox.json";

/// What the recordings below read of the mailbox.
#[derive(Deserialize)]
struct Mailbox {
    now: Timestamp,
    user: User,
    threads: Vec<GmailThread>,
}

#[derive(Deserialize)]
struct User {
    id: String,
}

static DEMO: LazyLock<Mailbox> = LazyLock::new(|| {
    let text = std::fs::read_to_string(golden_dir().join(MAILBOX)).expect("the demo mailbox");
    serde_json::from_str(&text).expect("a mailbox")
});

fn thread(id: &str) -> &'static GmailThread {
    let mut threads = DEMO.threads.iter();
    threads
        .find(|it| it.id == id)
        .expect("a thread of the mailbox")
}

fn message(id: &str) -> &'static GmailMessage {
    let mut messages = DEMO.threads.iter().flat_map(|it| &it.messages);
    messages
        .find(|it| it.id == id)
        .expect("a message of the mailbox")
}

/// The threads with these ids, in this order.
fn mapped(ids: &[String]) -> Vec<Thread> {
    let all = |it| map_thread(&DEMO.user.id, it, DEMO.now).expect("a thread with a date");
    let all: Vec<Thread> = DEMO.threads.iter().map(all).collect();
    ids.iter()
        .map(|id| {
            all.iter()
                .find(|it| it.id == *id)
                .expect("a thread")
                .clone()
        })
        .collect()
}

pub mod threads {
    use super::*;

    replay! { "demo/threads.json":
        maps_every_thread "mapGmailThreadToEmailThread" => |replay| {
            let recorded = replay.args("thread");
            assert!(DEMO.threads.iter().all(|it| recorded.contains(&it.id)));
            replay.run(|case| {
                json!(map_thread(&case.text("accountId"), thread(&case.text("thread")), case.now()))
            });
        };
    }
}

pub mod messages {
    use super::*;

    replay! { "demo/messages.json":
        parses_every_message "parseGmailMessage" => |replay| {
            let recorded = replay.args("message");
            let mut all = DEMO.threads.iter().flat_map(|it| &it.messages);
            assert!(all.all(|it| recorded.contains(&it.id)));
            replay.run(|case| {
                json!(parse_message(&case.text("accountId"), message(&case.text("message"))))
            });
        };
    }
}

pub mod rows {
    use super::*;

    replay! { "demo/rows.json":
        builds_the_rows_of_the_mailbox "buildMailRows" => |replay| replay.run(|case| {
            let threads = mapped(&case.arg::<Vec<String>>("threads"));
            let options = RowOptions {
                user_email: &case.text("userEmail"),
                open_keys: &case.arg("openKeys"),
                ask_ids: &case.arg("askIds"),
                clock: &case.clock(),
            };
            rows_to_json(&build_mail_rows(&threads, &options), &threads)
        });
    }
}
