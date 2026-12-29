//! The list of all mail in the inbox.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use mail_kernel::dates::Clock;
use mail_kernel::mail_rows::{MailRow, RowOptions, build_mail_rows};
use mail_kernel::types::Thread;
use std::cmp::Reverse;
use std::collections::HashSet;

pub struct Inbox {
    user_email: String,
    /// The inbox, the newest thread first. Then the rest of the mail, which
    /// only an id leads to.
    threads: Vec<Thread>,
    total: usize,
    open_bundles: HashSet<String>,
    rows: Vec<MailRow>,
    /// The rows hold the names of the days and the local times.
    built_for: (Date, TimeZone),
}

impl Inbox {
    pub(crate) fn new(user_email: String, mut threads: Vec<Thread>, clock: &Clock) -> Inbox {
        threads.sort_by_key(|it| (!is_in_inbox(it), Reverse(it.last_message_at)));
        let mut inbox = Inbox {
            total: threads.partition_point(is_in_inbox),
            user_email,
            threads,
            open_bundles: HashSet::new(),
            rows: Vec::new(),
            built_for: (today(clock), clock.zone.clone()),
        };
        inbox.build_rows(clock);
        inbox
    }

    /// The lines of the list. They point into [`Inbox::threads`].
    pub fn rows(&self) -> &[MailRow] {
        &self.rows
    }

    /// The threads of the inbox, the newest first.
    pub fn threads(&self) -> &[Thread] {
        &self.threads[..self.total]
    }

    /// The number after the heading "All mail".
    pub fn total(&self) -> usize {
        self.total
    }

    /// The subject in the second line of a row. A bundle shows its newest one.
    pub fn subject(&self, row: &MailRow) -> &str {
        let newest = self.threads_of(row).first();
        newest.map_or("", |it| &self.threads[*it].subject)
    }

    /// Whether the row is bold: one unread mail in a bundle is enough.
    pub fn is_unread(&self, row: &MailRow) -> bool {
        let mut threads = self.threads_of(row).iter();
        threads.any(|it| !self.threads[*it].is_read)
    }

    fn threads_of<'a>(&self, row: &'a MailRow) -> &'a [usize] {
        match row {
            MailRow::Day { .. } => &[],
            MailRow::Mail { thread, .. } => std::slice::from_ref(thread),
            MailRow::Bundle { threads, .. } => threads,
        }
    }

    /// Any thread of the mailbox, in the inbox or not.
    pub(crate) fn find(&self, thread_id: &str) -> Option<&Thread> {
        self.threads.iter().find(|it| it.id == thread_id)
    }

    /// The rows stay as they are: they do not know what is read.
    pub(crate) fn mark_as_read(&mut self, thread_id: &str) {
        let mut threads = self.threads.iter_mut();
        if let Some(thread) = threads.find(|it| it.id == thread_id) {
            thread.is_read = true;
        }
    }

    pub(crate) fn toggle_bundle(&mut self, key: String, clock: &Clock) {
        if !self.open_bundles.remove(&key) {
            self.open_bundles.insert(key);
        }
        self.build_rows(clock);
    }

    /// Builds the rows again when a new day has begun, or the time zone changed.
    pub(crate) fn follow(&mut self, clock: &Clock) {
        let (day, zone) = &self.built_for;
        if *day != today(clock) || *zone != clock.zone {
            self.build_rows(clock);
        }
    }

    fn build_rows(&mut self, clock: &Clock) {
        let options = RowOptions {
            user_email: &self.user_email,
            open_keys: &self.open_bundles,
            ask_ids: &HashSet::new(),
            clock,
        };
        self.rows = build_mail_rows(self.threads(), &options);
        self.built_for = (today(clock), clock.zone.clone());
    }
}

fn is_in_inbox(thread: &Thread) -> bool {
    let has_label = thread.label_ids.iter().any(|it| it == "INBOX");
    has_label && !thread.is_archived && !thread.is_trashed
}

fn today(clock: &Clock) -> Date {
    clock.zone.to_datetime(clock.now).date()
}
