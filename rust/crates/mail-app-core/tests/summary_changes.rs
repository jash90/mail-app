//! What the user does while mail is being summarized.

mod support;

use mail_app_core::{App, Effect, Event, Intent, Phase};
use support::*;

fn open(app: &mut App, name: &str) -> Vec<Effect> {
    app.handle(Intent::OpenThread(format!("acc_{name}")), &clock())
}

fn retry(app: &mut App, name: &str) -> Vec<Effect> {
    app.handle(Intent::RetrySummary(format!("acc_{name}")), &clock())
}

fn restart(app: &mut App) -> Vec<Effect> {
    app.handle(Intent::RestartSummaries, &clock())
}

/// The jobs that are stopped and started, as `-1 +2`.
fn jobs(effects: &[Effect]) -> String {
    let words: Vec<String> = effects
        .iter()
        .map(|it| match it {
            Effect::StopSummary { job } => format!("-{job}"),
            Effect::Summarize { job, .. } => format!("+{job}"),
            Effect::ReleaseModel => "release".into(),
            other => panic!("{other:?}"),
        })
        .collect();
    words.join(" ")
}

#[test]
fn a_retry_after_the_run_loads_the_model_once_more() {
    let (mut app, first) = running(unread(2));
    let second = job_in(&fail(&mut app, first, "No luck"));
    finish(&mut app, second, "Two.");

    assert_eq!(jobs(&retry(&mut app, "m1")), "+3");
    assert_eq!(shown(&app), ["m1 …", "m2: Two."]);
    assert_eq!(app.summaries().phase(), Phase::Done);
    assert_eq!(app.summaries().banner(), None);
    // A second tap changes nothing
    assert_eq!(retry(&mut app, "m1"), []);

    assert_eq!(jobs(&fail(&mut app, 3, "No luck again")), "release");
    assert_eq!(shown(&app), ["m1! No luck again", "m2: Two."]);
    assert_eq!(jobs(&retry(&mut app, "m1")), "+4");
    assert_eq!(jobs(&finish(&mut app, 4, "One.")), "release");
    assert_eq!(shown(&app), ["m1: One.", "m2: Two."]);
}

#[test]
fn a_retry_during_the_run_waits_for_its_turn() {
    let (mut app, first) = running(unread(3));
    let second = job_in(&fail(&mut app, first, "No luck"));
    assert_eq!(retry(&mut app, "m1"), []);
    assert_eq!(shown(&app), ["m1 …", "m2 …", "m3 …"]);

    // The user waits for it, so it comes before the rest
    let third = job_in(&finish(&mut app, second, "Two."));
    assert_eq!(app.summaries().banner(), Some("Summarizing 1 of 3…"));
    let fourth = job_in(&finish(&mut app, third, "One."));
    assert_eq!(shown(&app), ["m1: One.", "m2: Two.", "m3 …"]);
    assert_eq!(app.summaries().banner(), Some("Summarizing 3 of 3…"));
    assert_eq!(jobs(&finish(&mut app, fourth, "Three.")), "release");
}

#[test]
fn only_a_failure_can_be_tried_again() {
    let (mut app, first) = running(unread(3));
    finish(&mut app, first, "One.");
    for name in ["m1", "m2", "m3", "m4"] {
        assert_eq!(retry(&mut app, name), [], "{name}");
    }
    assert_eq!(shown(&app), ["m1: One.", "m2 …", "m3 …"]);
}

#[test]
fn a_restart_stops_the_run_before_the_next_one_starts() {
    let (mut app, first) = running(unread(2));
    assert_eq!(jobs(&restart(&mut app)), "-1 +2");
    assert_eq!(shown(&app), ["m1 …", "m2 …"]);

    // The old job had almost finished, or was cut off with half a sentence
    assert_eq!(finish(&mut app, first, "Old."), []);
    assert_eq!(finish(&mut app, first, "Old."), []);
    assert_eq!(shown(&app), ["m1 …", "m2 …"]);
    assert_eq!(finish(&mut app, 7, "From nowhere."), []);

    assert_eq!(jobs(&finish(&mut app, 2, "One.")), "+3");
    assert_eq!(shown(&app), ["m1: One.", "m2 …"]);
    // It is not kept either
    assert_eq!(jobs(&restart(&mut app)), "-3 +4");
    assert_eq!(finish(&mut app, 3, "Old."), []);
    assert_eq!(shown(&app), ["m1: One.", "m2 …"]);
    assert_eq!(jobs(&restart(&mut app)), "-4 +5");
    assert_eq!(shown(&app), ["m1: One.", "m2 …"]);
}

#[test]
fn a_restart_stops_a_retry_too() {
    let (mut app, first) = running(unread(1));
    fail(&mut app, first, "No luck");
    assert_eq!(jobs(&retry(&mut app, "m1")), "+2");
    assert_eq!(jobs(&restart(&mut app)), "-2 +3");
    assert_eq!(
        app.summaries().phase(),
        Phase::Summarizing {
            number: 1,
            total: 1
        }
    );
    assert_eq!(jobs(&finish(&mut app, 3, "One.")), "release");
}

#[test]
fn a_mail_that_is_read_leaves_the_list() {
    let (mut app, first) = running(unread(4));
    let second = job_in(&finish(&mut app, first, "One."));

    // One that is done, and one whose turn has not come
    assert_eq!(open(&mut app, "m1"), []);
    assert_eq!(open(&mut app, "m3"), []);
    assert_eq!(shown(&app), ["m2 …", "m4 …"]);
    // Its number is that of the run, which was made of four
    let third = job_in(&finish(&mut app, second, "Two."));
    assert_eq!(app.summaries().banner(), Some("Summarizing 4 of 4…"));
    assert_eq!(jobs(&finish(&mut app, third, "Four.")), "release");
    assert_eq!(shown(&app), ["m2: Two.", "m4: Four."]);

    // Reading it again, or one that was never in the list
    assert_eq!(open(&mut app, "m1"), []);
    assert_eq!(open(&mut app, "unknown"), []);
    assert_eq!(shown(&app), ["m2: Two.", "m4: Four."]);
}

#[test]
fn nobody_waits_for_the_summary_of_a_mail_that_is_read() {
    let (mut app, first) = running(unread(2));
    assert_eq!(jobs(&open(&mut app, "m1")), "-1 +2");
    assert_eq!(shown(&app), ["m2 …"]);
    assert_eq!(app.summaries().banner(), Some("Summarizing 2 of 2…"));
    assert_eq!(finish(&mut app, first, "Old."), []);

    // The last one: nothing is left to do
    assert_eq!(jobs(&open(&mut app, "m2")), "-2 release");
    assert_eq!(app.summaries().phase(), Phase::Done);
    assert!(shown(&app).is_empty());
}

#[test]
fn a_gap_is_filled_after_the_run() {
    let (mut app, first) = running(unread(22));
    let mut job = job_in(&finish(&mut app, first, "Done."));
    assert_eq!(open(&mut app, "m1"), []);
    assert_eq!(app.summaries().items().len(), 19, "not while it goes on");
    for _ in 2..20 {
        job = job_in(&finish(&mut app, job, "Done."));
    }

    // The model stays, because there is more to do
    let effects = finish(&mut app, job, "Done.");
    let next = job_in(&effects);
    assert_eq!(app.summaries().phase(), Phase::Done);
    assert_eq!(app.summaries().banner(), None);
    assert_eq!(app.summaries().items().len(), 20);
    assert_eq!(shown(&app).last().unwrap(), "m21 …");
    assert_eq!(jobs(&finish(&mut app, next, "New.")), "release");
    assert_eq!(shown(&app).last().unwrap(), "m21: New.");

    // Afterwards the next one comes at once
    let next = job_in(&open(&mut app, "m5"));
    assert_eq!(shown(&app).last().unwrap(), "m22 …");
    // Two gaps in a row do not make two jobs
    assert_eq!(open(&mut app, "m6"), []);
    assert_eq!(app.summaries().items().len(), 19);
    assert_eq!(jobs(&finish(&mut app, next, "Newer.")), "release");
}

#[test]
fn a_mail_that_came_in_can_fail_and_be_tried_again() {
    let (mut app, first) = running(unread(21));
    finish_all(&mut app, first);
    let job = job_in(&open(&mut app, "m1"));
    assert_eq!(jobs(&fail(&mut app, job, "No luck")), "release");
    assert_eq!(shown(&app).last().unwrap(), "m21! No luck");
    let job = job_in(&retry(&mut app, "m21"));
    assert_eq!(jobs(&finish(&mut app, job, "New.")), "release");
}

#[test]
fn a_restart_fills_the_gaps_itself() {
    let (mut app, _) = running(unread(21));
    app.handle(Intent::OpenThread("acc_m2".into()), &clock());
    restart(&mut app);
    assert_eq!(app.summaries().items().len(), 20);
    let effects = finish_all(&mut app, 2);
    assert_eq!(jobs(&effects), "release");
    assert_eq!(shown(&app).last().unwrap(), "m21: Done.");
}

#[test]
fn a_restart_after_everything_was_read_finds_nothing() {
    let (mut app, _) = running(unread(1));
    assert_eq!(jobs(&open(&mut app, "m1")), "-1 release");
    assert_eq!(restart(&mut app), []);
    assert_eq!(app.summaries().phase(), Phase::Done);
}

#[test]
fn an_answer_that_nobody_asked_for_does_nothing() {
    let mut app = app_with_model(unread(1));
    let event = Event::SummaryFinished {
        job: 1,
        result: Ok("From nowhere.".into()),
    };
    assert_eq!(app.receive(event, &clock()), []);
    assert!(shown(&app).is_empty());
}
