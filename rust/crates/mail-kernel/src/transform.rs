//! From the answers of the Gmail API to the mail the app keeps.

use crate::address::{extract_participants, parse_email_address, parse_email_address_list};
use crate::gmail::{GmailMessage, GmailThread, Header};
use crate::js;
use crate::mime::{extract_attachments, extract_body, header};
use crate::text::{clean_header_text, clean_snippet};
use crate::types::{Message, MessageHeaders, Thread};
use jiff::Timestamp;

const NO_SUBJECT: &str = "(No Subject)";

/// The thread for the list. `None` when it has no messages, or when they do
/// not say when they were sent.
pub fn map_thread(account_id: &str, thread: &GmailThread, now: Timestamp) -> Option<Thread> {
    let messages = &thread.messages;
    let (first, last) = (messages.first()?, messages.last()?);

    let mut label_ids: Vec<String> = Vec::new();
    for label in messages.iter().flat_map(|it| &it.label_ids) {
        if !label_ids.contains(label) {
            label_ids.push(label.clone());
        }
    }
    let has_label = |id: &str| label_ids.iter().any(|it| it == id);
    let snippet = thread.snippet.as_deref().filter(|it| !it.is_empty());

    Some(Thread {
        id: format!("{account_id}_{}", thread.id),
        account_id: account_id.to_owned(),
        provider_thread_id: thread.id.clone(),
        subject: clean_header_text(&first.payload.headers, "Subject", NO_SUBJECT),
        snippet: clean_snippet(snippet.unwrap_or(&last.snippet)),
        participants: extract_participants(messages),
        last_message_at: sent_at(last)?,
        message_count: messages.len(),
        is_read: !has_label("UNREAD"),
        is_starred: has_label("STARRED"),
        is_archived: !has_label("INBOX"),
        is_trashed: has_label("TRASH"),
        is_newsletter: messages.iter().any(|it| is_newsletter(&it.payload.headers)),
        is_auto_reply: messages.iter().any(|it| is_auto_reply(&it.payload.headers)),
        created_at: sent_at(first)?,
        updated_at: now,
        label_ids,
    })
}

/// The message with its body. `None` when it does not say when it was sent.
pub fn parse_message(account_id: &str, message: &GmailMessage) -> Option<Message> {
    let headers = &message.payload.headers;
    let value = |name: &str| header(headers, name).unwrap_or_default();
    let sent_at = sent_at(message)?;
    let reply_to = value("Reply-To");
    let references = header(headers, "References").map(|ids| {
        let ids = ids.split(js::is_space).filter(|id| !id.is_empty());
        ids.map(str::to_owned).collect()
    });

    Some(Message {
        id: format!("{account_id}_{}", message.id),
        account_id: account_id.to_owned(),
        provider_message_id: message.id.clone(),
        thread_id: format!("{account_id}_{}", message.thread_id),
        provider_thread_id: message.thread_id.clone(),
        subject: clean_header_text(headers, "Subject", NO_SUBJECT),
        snippet: clean_snippet(&message.snippet),
        from: parse_email_address(value("From")),
        to: parse_email_address_list(value("To")),
        cc: parse_email_address_list(value("Cc")),
        bcc: parse_email_address_list(value("Bcc")),
        reply_to: (!reply_to.is_empty()).then(|| parse_email_address(reply_to)),
        body: extract_body(&message.payload),
        attachments: extract_attachments(&message.id, &message.payload),
        headers: MessageHeaders {
            message_id: value("Message-ID").to_owned(),
            in_reply_to: header(headers, "In-Reply-To").map(str::to_owned),
            references,
        },
        size_estimate: message.size_estimate,
        is_newsletter: is_newsletter(headers),
        is_auto_reply: is_auto_reply(headers),
        created_at: sent_at,
        updated_at: sent_at,
    })
}

fn sent_at(message: &GmailMessage) -> Option<Timestamp> {
    let milliseconds = message.internal_date.parse().ok()?;
    Timestamp::from_millisecond(milliseconds).ok()
}

fn is_newsletter(headers: &[Header]) -> bool {
    let has_value = |name| header(headers, name).is_some_and(|it| !it.is_empty());
    has_value("List-Id") || has_value("List-Unsubscribe")
}

fn is_auto_reply(headers: &[Header]) -> bool {
    let submitted = header(headers, "Auto-Submitted").unwrap_or_default();
    !submitted.is_empty() && !submitted.eq_ignore_ascii_case("no")
}
