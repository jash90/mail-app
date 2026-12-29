//! Runs every recorded case against the port. Each function has a test of its
//! own, and `coverage` makes sure that no recording is left out.

use mail_kernel::mail_rows::MailRow;
use mail_kernel::types::Thread;
use serde_json::{Value, json};

/// Makes one test per recorded function of a file and lists them in `REPLAYED`.
macro_rules! replay {
    ($file:literal: $($test:ident $function:literal => $run:expr;)+) => {
        pub const REPLAYED: &[(&str, &str)] = &[$(($file, $function)),+];
        $(
            #[test]
            fn $test() {
                let run: fn(mail_golden::Replay) = $run;
                run(mail_golden::Replay::of($file, $function));
            }
        )+
    };
}

mod address;
mod batch;
mod coverage;
mod demo;
mod email_html;
mod encoding;
mod format_date;
mod mail_day;
mod mail_rows;
mod messages;
mod mime;
mod participant_utils;
mod sender;
mod summary;
mod text;
mod transform;

/// Rows the way they are recorded, with ids in place of threads.
fn rows_to_json(rows: &[MailRow], threads: &[Thread]) -> Value {
    let id = |index: &usize| threads[*index].id.as_str();
    let to_json = |row: &MailRow| match row {
        MailRow::Day { key, label } => json!({ "kind": "day", "key": key, "label": label }),
        MailRow::Mail {
            key,
            thread,
            name,
            time,
            needs_user,
            is_nested,
        } => json!({
            "kind": "mail", "key": key, "thread": id(thread), "name": name, "time": time,
            "needsUser": needs_user, "isNested": is_nested,
        }),
        MailRow::Bundle {
            key,
            threads,
            name,
            time,
            is_open,
        } => json!({
            "kind": "bundle", "key": key, "threads": threads.iter().map(id).collect::<Vec<_>>(),
            "name": name, "time": time, "isOpen": is_open,
        }),
    };
    rows.iter().map(to_json).collect()
}
