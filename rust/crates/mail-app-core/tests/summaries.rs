//! The run that summarizes the unread mail.

mod support;

use mail_app_core::{Effect, Event, Intent, Phase, SummaryState, Tab};
use mail_kernel::on_device::on_device_messages;
use mail_kernel::summary::SUMMARY_LIMIT;
use mail_kernel::types::{Participant, Thread};
use support::*;

const OPEN: Intent = Intent::SelectTab(Tab::Summary);

#[test]
fn the_run_starts_when_the_tab_is_first_opened() {
    let mut app = app_with_model(unread(3));
    assert_eq!(app.summaries().phase(), Phase::Idle);
    assert_eq!(app.summaries().banner(), None);
    assert!(shown(&app).is_empty());

    let effects = app.handle(OPEN, &clock());
    let messages = on_device_messages("Subject of m1", "Snippet of m1");
    assert_eq!(effects, [Effect::Summarize { job: 1, messages }]);
    assert_eq!(
        app.summaries().phase(),
        Phase::Summarizing {
            number: 1,
            total: 3
        }
    );
    assert_eq!(app.summaries().banner(), Some("Summarizing 1 of 3…"));
    assert_eq!(shown(&app), ["m1 …", "m2 …", "m3 …"]);

    // It goes on while the user is elsewhere, and does not start again
    assert_eq!(app.handle(Intent::SelectTab(Tab::Inbox), &clock()), []);
    assert_eq!(app.handle(OPEN, &clock()), []);
    let last = finish_all(&mut app, 1);
    assert_eq!(last, [Effect::ReleaseModel]);
    app.handle(Intent::SelectTab(Tab::Inbox), &clock());
    assert_eq!(app.handle(OPEN, &clock()), []);
}

#[test]
fn summaries_come_one_at_a_time() {
    let (mut app, first) = running(unread(3));
    let second = job_in(&finish(&mut app, first, "One."));
    assert_eq!(shown(&app), ["m1: One.", "m2 …", "m3 …"]);
    assert_eq!(app.summaries().banner(), Some("Summarizing 2 of 3…"));

    let third = job_in(&finish(&mut app, second, "Two."));
    assert_eq!(app.summaries().banner(), Some("Summarizing 3 of 3…"));
    assert!(first < second && second < third);

    assert_eq!(finish(&mut app, third, "Three."), [Effect::ReleaseModel]);
    assert_eq!(shown(&app), ["m1: One.", "m2: Two.", "m3: Three."]);
    assert_eq!(app.summaries().phase(), Phase::Done);
    assert_eq!(app.summaries().banner(), None);
}

#[test]
fn it_takes_twenty_unread_mails_of_the_inbox() {
    let read = Thread {
        is_read: true,
        ..thread("read", 0)
    };
    let archived = Thread {
        is_archived: true,
        ..thread("archived", 0)
    };
    let mut threads = unread(25);
    threads.reverse();
    threads.extend([read, archived]);
    let (app, _) = running(threads);
    let expected: Vec<String> = (1..=20).map(|it| format!("m{it} …")).collect();
    assert_eq!(shown(&app), expected);
    assert_eq!(app.summaries().banner(), Some("Summarizing 1 of 20…"));
}

#[test]
fn a_card_names_the_first_sender_even_if_it_is_the_user() {
    let started_by_user = Thread {
        participants: vec![
            Participant {
                name: Some("Jan".into()),
                email: USER.into(),
            },
            person("Ola"),
        ],
        ..thread("a", 1)
    };
    let without_a_name = Thread {
        participants: vec![Participant {
            name: None,
            email: "b@example.com".into(),
        }],
        ..thread("b", 2)
    };
    let (app, _) = running(vec![started_by_user, without_a_name]);
    let cards: Vec<_> = app
        .summaries()
        .items()
        .iter()
        .map(|it| (it.sender.as_str(), it.subject.as_str()))
        .collect();
    assert_eq!(
        cards,
        [("Jan", "Subject of a"), ("b@example.com", "Subject of b")]
    );
}

#[test]
fn without_unread_mail_the_run_is_over_at_once() {
    let read = Thread {
        is_read: true,
        ..thread("read", 1)
    };
    let mut app = app_with_model(vec![read]);
    assert_eq!(app.handle(OPEN, &clock()), []);
    assert_eq!(app.summaries().phase(), Phase::Done);
    assert!(shown(&app).is_empty());
}

#[test]
fn the_run_waits_until_the_model_is_checked() {
    for leaves in [false, true] {
        let mut app = app(unread(1));
        assert_eq!(app.handle(OPEN, &clock()), []);
        assert_eq!(app.summaries().phase(), Phase::Selecting);
        let banner = "Selecting most important emails…";
        assert_eq!(app.summaries().banner(), Some(banner));

        if leaves {
            app.handle(Intent::SelectTab(Tab::Inbox), &clock());
        }
        let effects = app.receive(Event::ModelChecked { installed: true }, &clock());
        assert_eq!(job_in(&effects), 1);
    }
}

#[test]
fn without_a_model_there_is_no_run() {
    let mut app = app(unread(1));
    app.handle(OPEN, &clock());
    let effects = app.receive(Event::ModelChecked { installed: false }, &clock());
    assert_eq!(effects, []);
    assert_eq!(app.summaries().phase(), Phase::Idle);
    assert_eq!(app.handle(Intent::RestartSummaries, &clock()), []);
    assert_eq!(app.handle(OPEN, &clock()), []);
    assert_eq!(app.summaries().phase(), Phase::Idle);
    assert!(shown(&app).is_empty());
}

#[test]
fn an_answer_is_cleaned() {
    let (mut app, first) = running(unread(4));
    let second = job_in(&finish(&mut app, first, "<think>Hm.</think>\n One. \n"));
    let long = "Zdanie, które ma swój koniec. ".repeat(30);
    let third = job_in(&finish(&mut app, second, &long));
    let fourth = job_in(&finish(&mut app, third, "<think>Still thinking"));
    finish(&mut app, fourth, " \n");

    let states = app.summaries().items().iter();
    let states: Vec<_> = states.map(|it| it.state.clone()).collect();
    assert_eq!(states[0], SummaryState::Ready("One.".into()));
    match &states[1] {
        SummaryState::Ready(summary) => {
            assert!(summary.chars().count() <= SUMMARY_LIMIT);
            assert!(summary.ends_with("koniec."));
        }
        other => panic!("{other:?}"),
    }
    let empty = SummaryState::Failed("Model zwrócił pustą odpowiedź".into());
    assert_eq!(states[2..], [empty.clone(), empty]);
}

#[test]
fn a_failure_stays_with_its_mail() {
    let (mut app, first) = running(unread(3));
    let second = job_in(&fail(&mut app, first, "Context is busy"));
    assert_eq!(shown(&app), ["m1! Context is busy", "m2 …", "m3 …"]);
    let third = job_in(&finish(&mut app, second, "Two."));
    assert_eq!(fail(&mut app, third, " "), [Effect::ReleaseModel]);
    let result = ["m1! Context is busy", "m2: Two.", "m3! Unknown error"];
    assert_eq!(shown(&app), result);
    assert_eq!(app.summaries().phase(), Phase::Done);

    // Only the user can start it again
    app.handle(Intent::SelectTab(Tab::Inbox), &clock());
    assert_eq!(app.handle(OPEN, &clock()), []);
    assert_eq!(shown(&app), result);
}

#[test]
fn results_are_kept_for_a_day() {
    let (mut app, first) = running(unread(2));
    let second = job_in(&finish(&mut app, first, "One."));
    fail(&mut app, second, "No luck");

    // Only what failed is asked again
    let almost = later(&clock(), 24 * 60 - 1);
    let effects = app.handle(Intent::RestartSummaries, &almost);
    let messages = on_device_messages("Subject of m2", "Snippet of m2");
    assert_eq!(effects, [Effect::Summarize { job: 3, messages }]);
    assert_eq!(shown(&app), ["m1: One.", "m2 …"]);
    assert_eq!(app.summaries().banner(), Some("Summarizing 2 of 2…"));
    app.receive(
        Event::SummaryFinished {
            job: 3,
            result: Ok("Two.".into()),
        },
        &almost,
    );

    // Everything is there
    assert_eq!(app.handle(Intent::RestartSummaries, &almost), []);
    assert_eq!(shown(&app), ["m1: One.", "m2: Two."]);
    assert_eq!(app.summaries().phase(), Phase::Done);

    // The first one is a day old, the second is not
    let day_later = later(&clock(), 24 * 60);
    let effects = app.handle(Intent::RestartSummaries, &day_later);
    assert_eq!(job_in(&effects), 4);
    assert_eq!(shown(&app), ["m1 …", "m2: Two."]);
    assert_eq!(app.summaries().banner(), Some("Summarizing 1 of 2…"));
}
