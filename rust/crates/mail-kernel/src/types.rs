//! Mail as the app keeps it, independent of where it came from. The field
//! names equal those of the TypeScript app, so recorded values can be compared.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// A person or an address in a mail.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Participant {
    pub name: Option<String>,
    pub email: String,
}

/// Both forms of a message. Either may be empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Body {
    pub text: String,
    pub html: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub message_id: String,
    pub filename: String,
    pub mime_type: String,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_id: Option<String>,
    pub is_inline: bool,
}

/// One conversation, as the list shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thread {
    /// `<account id>_<provider thread id>`
    pub id: String,
    pub account_id: String,
    pub provider_thread_id: String,
    pub subject: String,
    pub snippet: String,
    /// The senders of the messages, in the order they joined.
    pub participants: Vec<Participant>,
    pub last_message_at: Timestamp,
    pub message_count: usize,
    pub is_read: bool,
    pub is_starred: bool,
    pub is_archived: bool,
    pub is_trashed: bool,
    pub is_newsletter: bool,
    pub is_auto_reply: bool,
    pub label_ids: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A mail to send.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComposeMail {
    pub from: Option<Participant>,
    pub to: Vec<Participant>,
    pub cc: Vec<Participant>,
    pub bcc: Vec<Participant>,
    pub subject: String,
    /// Plain text, sent when there is no `body_html`.
    pub body: String,
    pub body_html: Option<String>,
    /// The `Message-ID` of the mail this one answers.
    pub in_reply_to: Option<String>,
    pub attachments: Vec<ComposeAttachment>,
}

/// A file that goes with a mail to send.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComposeAttachment {
    pub filename: String,
    pub mime_type: String,
    /// Base64.
    pub content: String,
}

/// The headers a reply needs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageHeaders {
    pub message_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_reply_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub references: Option<Vec<String>>,
}

/// One message of a thread, with its body.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// `<account id>_<provider message id>`
    pub id: String,
    pub account_id: String,
    pub provider_message_id: String,
    pub thread_id: String,
    pub provider_thread_id: String,
    pub subject: String,
    pub snippet: String,
    pub from: Participant,
    pub to: Vec<Participant>,
    pub cc: Vec<Participant>,
    pub bcc: Vec<Participant>,
    pub reply_to: Option<Participant>,
    pub body: Body,
    pub attachments: Vec<Attachment>,
    pub headers: MessageHeaders,
    pub size_estimate: u64,
    pub is_newsletter: bool,
    pub is_auto_reply: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
