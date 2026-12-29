//! The lines of the mail list.

use crate::dates::Clock;
use crate::mail_day::{day_key, format_mail_day, format_mail_time};
use crate::participants::{find_sender, sender_name};
use crate::types::Thread;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// A line of the list. Threads are given by their place in the slice that the
/// rows were built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MailRow {
    Day {
        key: String,
        label: String,
    },
    Mail {
        key: String,
        thread: usize,
        name: String,
        time: String,
        needs_user: bool,
        /// Shown under an open bundle, which names the sender already.
        is_nested: bool,
    },
    Bundle {
        key: String,
        /// Newest first.
        threads: Vec<usize>,
        name: String,
        time: String,
        is_open: bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct RowOptions<'a> {
    pub user_email: &'a str,
    /// Keys of the bundles that show their mail.
    pub open_keys: &'a HashSet<String>,
    /// Threads that need the user, which are never hidden in a bundle.
    pub ask_ids: &'a HashSet<String>,
    pub clock: &'a Clock,
}

/// All mail by day. Several mails of one sender on the same day take one line.
/// Expects the newest thread first.
pub fn build_mail_rows(threads: &[Thread], options: &RowOptions<'_>) -> Vec<MailRow> {
    let zone = &options.clock.zone;
    let day_of = |index: usize| zone.to_datetime(threads[index].last_message_at).date();
    let group_of = |index: usize| {
        let thread = &threads[index];
        if options.ask_ids.contains(&thread.id) {
            return thread.id.as_str();
        }
        find_sender(thread, options.user_email).map_or("", |it| it.email.as_str())
    };
    let time_of = |index: usize| format_mail_time(threads[index].last_message_at, zone);
    let mail = |index: usize, is_nested: bool| MailRow::Mail {
        key: threads[index].id.clone(),
        thread: index,
        name: sender_name(&threads[index], options.user_email),
        time: time_of(index),
        needs_user: options.ask_ids.contains(&threads[index].id),
        is_nested,
    };

    let mut rows = Vec::with_capacity(threads.len());
    for of_day in group_by(0..threads.len(), day_of) {
        let newest = threads[of_day[0]].last_message_at;
        let day = day_key(newest, zone);
        rows.push(MailRow::Day {
            key: day.clone(),
            label: format_mail_day(newest, options.clock),
        });
        for group in group_by(of_day, group_of) {
            let first = group[0];
            if group.len() == 1 {
                rows.push(mail(first, false));
                continue;
            }
            let key = format!("{day}:{}", group_of(first));
            let is_open = options.open_keys.contains(&key);
            let nested = if is_open { group.clone() } else { Vec::new() };
            rows.push(MailRow::Bundle {
                key,
                threads: group,
                name: sender_name(&threads[first], options.user_email),
                time: time_of(first),
                is_open,
            });
            rows.extend(nested.into_iter().map(|index| mail(index, true)));
        }
    }
    rows
}

/// Groups that keep the order of the items, and stand in the order in which
/// their first item came. None is empty.
fn group_by<K: Eq + Hash>(
    items: impl IntoIterator<Item = usize>,
    key_of: impl Fn(usize) -> K,
) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut places: HashMap<K, usize> = HashMap::new();
    for item in items {
        let place = *places.entry(key_of(item)).or_insert(groups.len());
        match groups.get_mut(place) {
            Some(group) => group.push(item),
            None => groups.push(vec![item]),
        }
    }
    groups
}
