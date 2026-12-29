//! The model on the device: is it there, get it, throw it away.

mod support;

use mail_app_core::{App, Effect, Event, Intent, ModelState, Phase, Tab, models};
use support::*;

const TOTAL: u64 = models::DEFAULT_MODEL.bytes;

fn send(app: &mut App, event: Event) -> Vec<Effect> {
    app.receive(event, &clock())
}

fn want(app: &mut App, intent: Intent) -> Vec<Effect> {
    app.handle(intent, &clock())
}

fn progress(done: u64) -> Event {
    Event::DownloadProgress { done, total: TOTAL }
}

fn checked(installed: bool) -> Event {
    Event::ModelChecked { installed }
}

/// An app without a model, with one unread mail.
fn without_model() -> App {
    let mut app = app(unread(1));
    assert_eq!(send(&mut app, checked(false)), []);
    app
}

fn downloading() -> App {
    let mut app = without_model();
    let effects = want(&mut app, Intent::DownloadModel);
    assert_eq!(effects, [Effect::DownloadModel]);
    app
}

#[test]
fn nothing_can_be_done_before_the_model_is_checked() {
    let mut app = app(unread(1));
    assert_eq!(app.model().state(), &ModelState::Checking);
    assert_eq!(app.model().status(), "");
    assert_eq!(want(&mut app, Intent::DownloadModel), []);
    assert_eq!(want(&mut app, Intent::CancelDownload), []);
    assert_eq!(want(&mut app, Intent::DeleteModel), []);
    assert_eq!(app.model().state(), &ModelState::Checking);
}

#[test]
fn a_missing_model_is_downloaded() {
    let mut app = without_model();
    assert_eq!(app.model().state(), &ModelState::Missing);
    assert_eq!(app.model().status(), "Pobierz");
    assert_eq!(app.model().progress(), None);
    assert!(app.model().can_download());

    assert_eq!(
        want(&mut app, Intent::DownloadModel),
        [Effect::DownloadModel]
    );
    let at = |done| ModelState::Downloading { done, total: TOTAL };
    assert_eq!(app.model().state(), &at(0));
    assert_eq!(app.model().status(), "0%");
    assert!(!app.model().can_download());
    assert_eq!(want(&mut app, Intent::DownloadModel), []);

    assert_eq!(send(&mut app, progress(TOTAL / 4)), []);
    assert_eq!(app.model().state(), &at(TOTAL / 4));
    assert_eq!(app.model().status(), "25%");
    assert_eq!(app.model().progress(), Some(0.25));

    assert_eq!(send(&mut app, Event::DownloadFinished(Ok(()))), []);
    assert_eq!(app.model().state(), &ModelState::Installed);
    assert_eq!(app.model().status(), "● Aktywny");
    assert_eq!(app.model().progress(), None);
    assert_eq!(want(&mut app, Intent::DownloadModel), []);
}

/// `Math.round` of the current app.
#[test]
fn a_percentage_is_rounded() {
    for (done, total, status, progress) in [
        (0, 1000, "0%", 0.0),
        (4, 1000, "0%", 0.004),
        (5, 1000, "1%", 0.005),
        (994, 1000, "99%", 0.994),
        (995, 1000, "100%", 0.995),
        (1000, 1000, "100%", 1.0),
        (2000, 1000, "100%", 1.0),
        (7, 0, "0%", 0.0),
    ] {
        let mut app = downloading();
        send(&mut app, Event::DownloadProgress { done, total });
        assert_eq!(app.model().status(), status, "{done} of {total}");
        assert_eq!(app.model().progress(), Some(progress), "{done} of {total}");
    }
}

#[test]
fn the_run_follows_the_download_when_the_tab_is_open() {
    let mut app = without_model();
    want(&mut app, Intent::SelectTab(Tab::Summary));
    want(&mut app, Intent::DownloadModel);
    let effects = send(&mut app, Event::DownloadFinished(Ok(())));
    assert_eq!(job_in(&effects), 1);

    // Otherwise the tab starts it
    let mut app = without_model();
    want(&mut app, Intent::SelectTab(Tab::Summary));
    want(&mut app, Intent::DownloadModel);
    want(&mut app, Intent::SelectTab(Tab::Inbox));
    assert_eq!(send(&mut app, Event::DownloadFinished(Ok(()))), []);
    let effects = want(&mut app, Intent::SelectTab(Tab::Summary));
    assert_eq!(job_in(&effects), 1);
}

#[test]
fn a_failed_download_says_why_and_can_be_repeated() {
    for (message, shown) in [
        ("Brak połączenia z serwerem.", "Brak połączenia z serwerem."),
        (" ", "Pobieranie nie powiodło się"),
    ] {
        let mut app = downloading();
        want(&mut app, Intent::SelectTab(Tab::Summary));
        send(&mut app, progress(1000));
        let failure = Event::DownloadFinished(Err(message.into()));
        assert_eq!(send(&mut app, failure), []);
        assert_eq!(app.model().state(), &ModelState::Failed(shown.into()));
        assert_eq!(app.model().status(), "Pobierz");
        assert_eq!(app.summaries().phase(), Phase::Idle);

        assert!(app.model().can_download());
        assert_eq!(
            want(&mut app, Intent::DownloadModel),
            [Effect::DownloadModel]
        );
        assert_eq!(app.model().status(), "0%");
    }
}

#[test]
fn a_download_can_be_cancelled_once() {
    let mut app = downloading();
    send(&mut app, progress(1000));
    assert!(app.model().can_cancel());
    let effects = want(&mut app, Intent::CancelDownload);
    assert_eq!(effects, [Effect::CancelDownload]);
    assert!(!app.model().can_cancel());
    assert_eq!(want(&mut app, Intent::CancelDownload), []);
    assert_eq!(want(&mut app, Intent::DownloadModel), []);

    assert_eq!(send(&mut app, Event::DownloadCancelled), []);
    assert_eq!(app.model().state(), &ModelState::Missing);
    // A report that was on its way
    send(&mut app, progress(2000));
    assert_eq!(app.model().state(), &ModelState::Missing);

    assert_eq!(
        want(&mut app, Intent::DownloadModel),
        [Effect::DownloadModel]
    );
    assert!(app.model().can_cancel());
}

#[test]
fn how_a_cancelled_download_ends_is_up_to_the_file() {
    // The runtime may report the cancel as a failure, which it is not
    let mut app = downloading();
    want(&mut app, Intent::CancelDownload);
    send(&mut app, Event::DownloadFinished(Err("Anulowano".into())));
    assert_eq!(app.model().state(), &ModelState::Missing);

    // The last byte came before the cancel
    let mut app = downloading();
    want(&mut app, Intent::CancelDownload);
    send(&mut app, Event::DownloadFinished(Ok(())));
    assert_eq!(app.model().state(), &ModelState::Installed);
}

#[test]
fn the_model_stays_while_it_writes() {
    let (mut app, first) = running(unread(2));
    assert!(!app.can_delete_model());
    assert_eq!(want(&mut app, Intent::DeleteModel), []);
    assert_eq!(app.model().state(), &ModelState::Installed);

    let second = job_in(&fail(&mut app, first, "No luck"));
    assert_eq!(want(&mut app, Intent::DeleteModel), []);
    assert_eq!(finish(&mut app, second, "Two."), [Effect::ReleaseModel]);
    assert!(app.can_delete_model());

    let third = job_in(&want(&mut app, Intent::RetrySummary("acc_m1".into())));
    assert_eq!(want(&mut app, Intent::DeleteModel), []);
    finish(&mut app, third, "One.");
    assert_eq!(want(&mut app, Intent::DeleteModel), [Effect::DeleteModel]);
    assert_eq!(app.model().state(), &ModelState::Missing);
    assert!(!app.can_delete_model());
}

#[test]
fn after_deleting_the_tab_waits_for_a_model_again() {
    let (mut app, first) = running(unread(2));
    let second = job_in(&finish(&mut app, first, "One."));
    fail(&mut app, second, "No luck");
    want(&mut app, Intent::DeleteModel);

    // Nothing could answer a retry
    assert!(shown(&app).is_empty());
    assert_eq!(app.summaries().phase(), Phase::Idle);
    for intent in [
        Intent::RetrySummary("acc_m2".into()),
        Intent::RestartSummaries,
        Intent::DeleteModel,
    ] {
        assert_eq!(want(&mut app, intent), []);
    }

    // What was written before is still there
    want(&mut app, Intent::DownloadModel);
    let effects = send(&mut app, Event::DownloadFinished(Ok(())));
    assert_eq!(job_in(&effects), 3);
    assert_eq!(shown(&app), ["m1: One.", "m2 …"]);
}

/// Another copy of the app or the user himself may delete the file. The runtime
/// finds out when it needs the model.
#[test]
fn a_model_that_is_gone_ends_the_run_and_is_offered_again() {
    let (mut app, first) = running(unread(3));
    let second = job_in(&finish(&mut app, first, "One."));

    let stopped = Effect::StopSummary { job: second };
    let effects = send(&mut app, checked(false));
    assert_eq!(effects, [stopped, Effect::ReleaseModel]);
    assert_eq!(app.model().state(), &ModelState::Missing);
    assert_eq!(app.model().status(), "Pobierz");
    assert!(app.model().can_download() && !app.can_delete_model());
    assert_eq!(app.summaries().phase(), Phase::Idle);
    assert_eq!(app.summaries().banner(), None);
    assert!(shown(&app).is_empty());

    // The job had failed for the same reason
    assert_eq!(fail(&mut app, second, "No file"), []);
    assert_eq!(want(&mut app, Intent::RestartSummaries), []);
    assert!(shown(&app).is_empty());

    let effects = want(&mut app, Intent::DownloadModel);
    assert_eq!(effects, [Effect::DownloadModel]);
    let third = job_in(&send(&mut app, Event::DownloadFinished(Ok(()))));
    assert!(third > second);
    assert_eq!(shown(&app), ["m1: One.", "m2 …", "m3 …"]);
}

#[test]
fn a_model_that_is_gone_ends_a_retry_as_well() {
    let (mut app, first) = running(unread(1));
    fail(&mut app, first, "No luck");
    let retry = job_in(&want(&mut app, Intent::RetrySummary("acc_m1".into())));
    let stopped = Effect::StopSummary { job: retry };
    let effects = send(&mut app, checked(false));
    assert_eq!(effects, [stopped, Effect::ReleaseModel]);
    assert!(shown(&app).is_empty());
}

#[test]
fn after_a_delete_the_card_shows_what_became_of_the_file() {
    let deleting = || {
        let (mut app, first) = running(unread(1));
        finish(&mut app, first, "One.");
        assert_eq!(want(&mut app, Intent::DeleteModel), [Effect::DeleteModel]);
        app
    };
    let mut app = deleting();
    assert_eq!(send(&mut app, checked(false)), []);
    assert_eq!(app.model().state(), &ModelState::Missing);
    assert!(shown(&app).is_empty());

    // The system did not let it go
    let mut app = deleting();
    assert_eq!(send(&mut app, checked(true)), []);
    assert_eq!(app.model().state(), &ModelState::Installed);
    assert_eq!(app.model().status(), "● Aktywny");
    assert!(!app.model().can_download() && app.can_delete_model());
    assert_eq!(shown(&app), ["m1: One."]);
}

/// The user was faster, and the download finds out for itself.
#[test]
fn a_download_does_not_care_about_an_older_check() {
    for installed in [false, true] {
        let mut app = downloading();
        send(&mut app, progress(1000));
        assert_eq!(send(&mut app, checked(installed)), []);
        let state = ModelState::Downloading {
            done: 1000,
            total: TOTAL,
        };
        assert_eq!(app.model().state(), &state);
    }
}

#[test]
fn a_check_after_a_failed_download_keeps_the_reason() {
    let failed = || {
        let mut app = downloading();
        send(&mut app, Event::DownloadFinished(Err("No network".into())));
        app
    };
    let mut app = failed();
    send(&mut app, checked(false));
    let reason = ModelState::Failed("No network".into());
    assert_eq!(app.model().state(), &reason);

    let mut app = failed();
    send(&mut app, checked(true));
    assert_eq!(app.model().state(), &ModelState::Installed);
}

#[test]
fn events_that_do_not_fit_change_nothing() {
    let mut app = without_model();
    for event in [
        progress(1),
        Event::DownloadFinished(Ok(())),
        Event::DownloadFinished(Err("Late".into())),
        Event::DownloadCancelled,
    ] {
        assert_eq!(send(&mut app, event), []);
        assert_eq!(app.model().state(), &ModelState::Missing);
    }

    let (mut app, _) = running(unread(2));
    assert_eq!(send(&mut app, checked(true)), []);
    assert_eq!(app.model().state(), &ModelState::Installed);
    assert_eq!(shown(&app), ["m1 …", "m2 …"]);
}

#[test]
fn the_card_names_the_model() {
    let app = app(Vec::new());
    assert_eq!(app.model().file(), &models::DEFAULT_MODEL);
    assert_eq!(app.model().size(), "1.3 GB");
    assert_eq!(
        app.model().delete_question(),
        "Usunąć \"Qwen 3.5 2B (Alibaba)\"? Można go pobrać ponownie."
    );
}
