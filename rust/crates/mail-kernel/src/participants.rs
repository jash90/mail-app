//! Who a thread is with.

use crate::encoding::fix_text_encoding;
use crate::types::{Participant, Thread};

/// The first person in the thread other than the user.
pub fn correspondent<'a>(
    participants: &'a [Participant],
    user_email: &str,
) -> Option<&'a Participant> {
    let user = user_email.to_lowercase();
    participants
        .iter()
        .find(|it| it.email.to_lowercase() != user)
}

/// The name of the first person in the thread, who may be the user.
pub fn sender_display_name(participants: &[Participant]) -> String {
    let name = participants.first().and_then(name_or_address);
    name.unwrap_or("Unknown").to_owned()
}

/// Who the thread is with, even when the user wrote the first message.
pub fn sender(thread: &Thread, user_email: &str) -> Participant {
    find_sender(thread, user_email).cloned().unwrap_or_default()
}

pub(crate) fn find_sender<'a>(thread: &'a Thread, user_email: &str) -> Option<&'a Participant> {
    correspondent(&thread.participants, user_email).or(thread.participants.first())
}

/// The name of the sender, or the address when there is none.
pub fn sender_name(thread: &Thread, user_email: &str) -> String {
    let name = find_sender(thread, user_email).and_then(name_or_address);
    fix_text_encoding(name.unwrap_or("Unknown sender"))
}

fn name_or_address(person: &Participant) -> Option<&str> {
    let name = person.name.as_deref().unwrap_or_default();
    [name, &person.email].into_iter().find(|it| !it.is_empty())
}
