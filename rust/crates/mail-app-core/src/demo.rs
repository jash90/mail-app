//! A mailbox of made-up mail. It takes the way of real mail: from the answers
//! of the Gmail API through the kernel.

use crate::Mailbox;
use jiff::ToSpan;
use jiff::civil::Time;
use mail_kernel::dates::Clock;
use mail_kernel::gmail::GmailThread;
use mail_kernel::json::from_json;
use mail_kernel::transform::{map_thread, parse_message};
use mail_kernel::types::Participant;
use serde::Deserialize;
use std::collections::HashMap;

const DEMO: &str = include_str!("../../../golden/demo/mailbox.json");

/// `golden/SCHEMA.md` describes the file.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Demo {
    user: User,
    threads: Vec<GmailThread>,
    /// By the id of the message.
    sent_at: HashMap<String, SentAt>,
}

#[derive(Deserialize)]
struct User {
    id: String,
    #[serde(flatten)]
    person: Participant,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SentAt {
    days_ago: i64,
    at: Time,
}

/// The demo mailbox, as if its mail had come in the last days.
pub fn demo_mailbox(clock: &Clock) -> Mailbox {
    let mut demo: Demo = from_json(DEMO).expect("the demo mailbox");
    move_to_today(&mut demo, clock);

    let account = &demo.user.id;
    let mut mailbox = Mailbox {
        user: demo.user.person,
        ..Mailbox::default()
    };
    for demo_thread in &demo.threads {
        let Some(thread) = map_thread(account, demo_thread, clock.now) else {
            continue;
        };
        let messages = demo_thread.messages.iter();
        let messages = messages.filter_map(|it| parse_message(account, it));
        mailbox
            .messages
            .insert(thread.id.clone(), messages.collect());
        mailbox.threads.push(thread);
    }
    mailbox
}

const MINUTE: i64 = 60_000;

/// What `threadTimestamps` of the original demo does: no message comes from the
/// future, and those of a thread stay in order.
fn move_to_today(demo: &mut Demo, clock: &Clock) {
    let today = clock.zone.to_datetime(clock.now).date();
    for thread in &mut demo.threads {
        let mut latest = clock.now.as_millisecond() - 2 * MINUTE;
        for message in thread.messages.iter_mut().rev() {
            let SentAt { days_ago, at } = &demo.sent_at[&message.id];
            let day = today.saturating_sub(days_ago.days());
            let planned = clock.zone.to_timestamp(day.to_datetime(*at));
            let planned = planned.map_or(latest, |it| it.as_millisecond());
            let sent = planned.min(latest);
            message.internal_date = sent.to_string();
            latest = sent - 3 * MINUTE;
        }
    }
}
