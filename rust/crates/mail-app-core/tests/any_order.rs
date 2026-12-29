//! Rules that hold whatever the user does and whenever the engine answers.

mod support;

use mail_app_core::{App, Effect, Event, Intent, Phase, SummaryState, Tab};
use mail_kernel::chat::ChatMessage;
use mail_kernel::dates::Clock;
use std::collections::HashSet;
use support::*;

const MAILS: u32 = 24;

/// Numbers that look random and are the same in every run.
struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) % sides
    }
}

/// Does what the effects say, and fails when they make no sense.
#[derive(Default)]
struct Runtime {
    has_file: bool,
    is_downloading: bool,
    is_loaded: bool,
    last_job: u64,
    /// The job and the mail it is about.
    running: Option<(u64, String)>,
    stopped: Vec<u64>,
}

fn subject_in(messages: &[ChatMessage]) -> String {
    let question = &messages.last().expect("a question").content;
    let first_line = question.lines().next().expect("a subject");
    first_line.trim_start_matches("Subject: ").to_owned()
}

impl Runtime {
    fn run(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Summarize { job, messages } => {
                    assert!(self.has_file, "a model");
                    assert_eq!(self.running, None, "one job at a time");
                    assert!(job > self.last_job, "a new number");
                    self.last_job = job;
                    self.is_loaded = true;
                    self.running = Some((job, subject_in(&messages)));
                }
                Effect::StopSummary { job } => {
                    let running = self.running.take().expect("a job to stop");
                    assert_eq!(running.0, job);
                    self.stopped.push(job);
                }
                Effect::ReleaseModel => {
                    assert!(self.is_loaded && self.running.is_none());
                    self.is_loaded = false;
                }
                Effect::DeleteModel => {
                    assert!(self.has_file && !self.is_loaded);
                    self.has_file = false;
                }
                Effect::DownloadModel => {
                    assert!(!self.has_file && !self.is_downloading);
                    self.is_downloading = true;
                }
                Effect::CancelDownload => assert!(self.is_downloading),
                other => panic!("{other:?}"),
            }
        }
    }

    /// Something that a runtime may report now.
    fn event(&mut self, dice: &mut Dice) -> Option<Event> {
        if self.is_downloading {
            let event = match dice.roll(4) {
                0 => Event::DownloadFinished(Ok(())),
                1 => Event::DownloadFinished(Err("No network".into())),
                2 => Event::DownloadCancelled,
                _ => return Some(Event::DownloadProgress { done: 1, total: 2 }),
            };
            self.is_downloading = false;
            self.has_file = event == Event::DownloadFinished(Ok(()));
            return Some(event);
        }
        if !self.stopped.is_empty() && dice.roll(3) == 0 {
            let job = self.stopped.swap_remove(0);
            let result = Ok("Late.".into());
            return Some(Event::SummaryFinished { job, result });
        }
        let (job, subject) = self.running.take()?;
        let result = match dice.roll(5) {
            0 => Err("No luck".into()),
            1 => Ok("<think>".into()),
            _ => Ok(format!("About {subject}.")),
        };
        Some(Event::SummaryFinished { job, result })
    }
}

fn intent(dice: &mut Dice) -> Intent {
    let mail = |dice: &mut Dice| format!("acc_m{}", dice.roll(MAILS + 2));
    match dice.roll(16) {
        0..3 => Intent::SelectTab(Tab::Summary),
        3 => Intent::SelectTab(Tab::Inbox),
        4..6 => Intent::OpenThread(mail(dice)),
        6 => Intent::CloseThread,
        7..9 => Intent::RestartSummaries,
        9..13 => Intent::RetrySummary(mail(dice)),
        13 => Intent::CancelDownload,
        14 => Intent::DeleteModel,
        _ => Intent::DownloadModel,
    }
}

fn check(app: &App, runtime: &Runtime) {
    let summaries = app.summaries();
    let items = summaries.items();
    let threads = app.inbox().threads();
    let ids: HashSet<&str> = items.iter().map(|it| it.thread_id.as_str()).collect();
    assert_eq!(ids.len(), items.len(), "every mail once");
    assert!(items.len() <= 20);

    let is_loading = items.iter().any(|it| it.state == SummaryState::Loading);
    assert_eq!(
        is_loading,
        runtime.running.is_some(),
        "nobody waits for ever"
    );
    assert_eq!(
        runtime.is_loaded,
        runtime.running.is_some(),
        "memory is freed"
    );
    assert_eq!(app.can_delete_model(), runtime.has_file && !is_loading);
    match summaries.phase() {
        Phase::Idle | Phase::Selecting => assert!(items.is_empty()),
        Phase::Summarizing { number, total } => {
            assert!(is_loading && number >= 1 && number <= total && total <= 20);
        }
        Phase::Done => {
            // Nothing is left out while there is room
            let unread = threads.iter().filter(|it| !it.is_read).count();
            assert_eq!(items.len(), unread.min(20));
        }
    }
    for item in items {
        let thread = threads.iter().find(|it| it.id == item.thread_id);
        assert!(!thread.expect("a thread of the inbox").is_read);
        if let SummaryState::Ready(summary) = &item.state {
            assert_eq!(*summary, format!("About {}.", item.subject));
        }
    }
}

#[test]
fn the_rules_hold_in_any_order() {
    let mut runs = 0;
    for seed in 0..400 {
        let mut dice = Dice(seed);
        let mut app = app(unread(MAILS as usize));
        let mut runtime = Runtime {
            has_file: dice.roll(2) == 0,
            ..Runtime::default()
        };
        let mut time: Clock = clock();
        let installed = runtime.has_file;
        runtime.run(app.receive(Event::ModelChecked { installed }, &time));
        for _ in 0..200 {
            time = later(&time, i64::from(dice.roll(90)));
            let effects = if dice.roll(2) == 0 {
                app.handle(intent(&mut dice), &time)
            } else if let Some(event) = runtime.event(&mut dice) {
                app.receive(event, &time)
            } else {
                continue;
            };
            runtime.run(effects);
            check(&app, &runtime);
        }
        runs += u32::from(runtime.last_job > 20);
    }
    // Or the test would only show that nothing happens
    assert!(runs > 100, "{runs}");
}
