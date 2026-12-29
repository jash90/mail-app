//! Mail that the checks on the platforms look for: hostile HTML and plain text.

use mail_app_core::Mailbox;
use mail_kernel::dates::Clock;
use mail_kernel::encoding::base64_url_encode;
use mail_kernel::gmail::{GmailMessage, GmailThread, Header, PartBody, Payload};
use mail_kernel::transform::{map_thread, parse_message};

const HOSTILE: &str = include_str!("../../../golden/extra/hostile.html");
const PLAIN_TEXT: &str =
    "Cześć,\n\n1 < 2 & 3 > 2, a <b>to nie jest pogrubione</b>.\n\nPozdrawiam\nJan";

/// Puts them on top of the list, as the way of real mail would.
pub fn add_to(mut mailbox: Mailbox, clock: &Clock) -> Mailbox {
    for (id, subject, mime_type, body) in [
        ("sample1", "Plain text", "text/plain", PLAIN_TEXT),
        ("sample2", "Hostile", "text/html", HOSTILE),
    ] {
        let header = |name: &str, value: &str| Header {
            name: name.into(),
            value: value.into(),
        };
        let message = GmailMessage {
            id: id.into(),
            thread_id: id.into(),
            label_ids: vec!["INBOX".into(), "UNREAD".into()],
            snippet: subject.into(),
            internal_date: clock.now.as_millisecond().to_string(),
            payload: Payload {
                mime_type: mime_type.into(),
                headers: vec![
                    header("Subject", subject),
                    header("From", &format!("Sample <{id}@example.com>")),
                ],
                body: PartBody {
                    data: Some(base64_url_encode(body)),
                    ..PartBody::default()
                },
                ..Payload::default()
            },
            ..GmailMessage::default()
        };
        let thread = GmailThread {
            id: id.into(),
            messages: vec![message],
            ..GmailThread::default()
        };
        let messages = thread.messages.iter();
        let messages = messages
            .filter_map(|it| parse_message("sample", it))
            .collect();
        if let Some(thread) = map_thread("sample", &thread, clock.now) {
            mailbox.messages.insert(thread.id.clone(), messages);
            mailbox.threads.push(thread);
        }
    }
    mailbox
}
