//! The thread that is being read.

use mail_kernel::dates::{Clock, relative_date_fine};
use mail_kernel::html::PageMessage;
use mail_kernel::types::{Message, Thread};

/// What stands where a thread is read.
#[derive(Clone, Copy, Debug)]
pub enum ThreadView<'a> {
    Closed,
    /// "Failed to load thread": nothing is known about it.
    Failed,
    Open(ShownThread<'a>),
}

#[derive(Clone, Copy, Debug)]
pub struct ShownThread<'a> {
    pub id: &'a str,
    pub subject: &'a str,
    /// The number of the page. A page belongs to one number for ever: build it
    /// from [`ShownThread::messages`] when the number is new, and only then,
    /// because a page that is loaded again loses the place of the reader.
    pub page: u64,
    messages: &'a [Message],
    sent: &'a [String],
    user_email: &'a str,
}

impl<'a> ShownThread<'a> {
    /// The messages, the oldest first, for the page or for a view of plain text.
    pub fn messages(&self) -> impl ExactSizeIterator<Item = PageMessage<'a>> + use<'a> {
        let user = self.user_email.to_lowercase();
        self.messages
            .iter()
            .zip(self.sent)
            .map(move |(message, sent)| PageMessage {
                html: &message.body.html,
                text: text_of(message),
                is_mine: !user.is_empty() && message.from.email.to_lowercase() == user,
                is_newsletter: message.is_newsletter,
                is_auto_reply: message.is_auto_reply,
                sent,
            })
    }
}

/// Many mails are HTML only. Where HTML cannot be shown, the preview is better
/// than nothing.
fn text_of(message: &Message) -> &str {
    let text = &message.body.text;
    if text.trim().is_empty() {
        &message.snippet
    } else {
        text
    }
}

/// What the app remembers about the thread that is open.
pub(crate) struct Reading {
    pub(crate) thread_id: String,
    page: u64,
    /// When each message was sent, as seen from the moment of opening.
    sent: Vec<String>,
}

impl Reading {
    pub(crate) fn new(
        thread_id: String,
        page: u64,
        messages: &[Message],
        clock: &Clock,
    ) -> Reading {
        let messages = messages.iter();
        Reading {
            thread_id,
            page,
            sent: messages
                .map(|it| relative_date_fine(it.created_at, clock))
                .collect(),
        }
    }

    pub(crate) fn show<'a>(
        &'a self,
        thread: &'a Thread,
        messages: &'a [Message],
        user_email: &'a str,
    ) -> ShownThread<'a> {
        ShownThread {
            id: &thread.id,
            subject: &thread.subject,
            page: self.page,
            messages,
            sent: &self.sent,
            user_email,
        }
    }
}
