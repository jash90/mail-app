//! A recording that no test replays proves nothing.

use mail_golden::{Recording, recorded_files};
use std::collections::BTreeSet;

/// Every module with a list of what it replays.
const REPLAYED: [&[(&str, &str)]; 17] = [
    super::address::REPLAYED,
    super::batch::REPLAYED,
    super::demo::messages::REPLAYED,
    super::demo::rows::REPLAYED,
    super::demo::threads::REPLAYED,
    super::email_html::REPLAYED,
    super::encoding::REPLAYED,
    super::format_date::REPLAYED,
    super::mail_day::REPLAYED,
    super::mail_rows::REPLAYED,
    super::messages::REPLAYED,
    super::mime::REPLAYED,
    super::participant_utils::REPLAYED,
    super::sender::REPLAYED,
    super::summary::REPLAYED,
    super::text::REPLAYED,
    super::transform::REPLAYED,
];

#[test]
fn every_recorded_function_is_replayed() {
    let replayed: BTreeSet<(String, String)> = REPLAYED
        .concat()
        .iter()
        .map(|(file, function)| (file.to_string(), function.to_string()))
        .collect();

    let mut recorded = BTreeSet::new();
    for file in recorded_files() {
        if file == super::demo::MAILBOX {
            continue;
        }
        let functions = Recording::read(&file).functions;
        assert!(!functions.is_empty(), "golden/{file} records nothing");
        for (function, cases) in functions {
            assert!(!cases.is_empty(), "{function} in golden/{file}: no cases");
            recorded.insert((file.clone(), function));
        }
    }

    let forgotten: Vec<_> = recorded.difference(&replayed).collect();
    assert!(
        forgotten.is_empty(),
        "recorded, but not replayed: {forgotten:?}"
    );
}

#[test]
fn the_name_of_a_case_is_unique() {
    for file in recorded_files() {
        if file == super::demo::MAILBOX {
            continue;
        }
        for (function, cases) in Recording::read(&file).functions {
            let mut names = BTreeSet::new();
            for case in cases {
                assert!(
                    names.insert(case.to_string()),
                    "{function} in golden/{file}: two cases are named {case}"
                );
            }
        }
    }
}
