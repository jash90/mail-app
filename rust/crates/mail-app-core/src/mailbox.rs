//! The mail of an account.

use mail_kernel::types::{Message, Participant, Thread};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mailbox {
    pub user: Participant,
    /// Of every label, in any order.
    pub threads: Vec<Thread>,
    /// By the id of their thread.
    pub messages: HashMap<String, Vec<Message>>,
}
