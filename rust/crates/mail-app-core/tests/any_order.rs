//! Rules that hold whatever the user does, whenever the engine answers and
//! whatever happens to the file of the model.

mod support;

use mail_app_core::{App, Effect, Event, Intent, ModelState, Phase, SummaryState, Tab};
use mail_kernel::chat::ChatMessage;
use mail_kernel::dates::Clock;
use std::collections::{HashSet, VecDeque};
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

/// Does what the effects say, one after the other, and fails when they make no
/// sense.
#[derive(Default)]
struct Runtime {
    has_file: bool,
    is_loaded: bool,
    waiting: VecDeque<Effect>,
    /// On their way to the app.
    events: VecDeque<Event>,
    /// Another program has changed the file, and the app was not told since.
    is_deceived: bool,

    // What the app has asked for and not heard of yet
    job: Option<u64>,
    is_downloading: bool,
    is_cancelled: bool,
    /// Until it is released.
    wants_model: bool,
    last_job: u64,
    stopped: HashSet<u64>,
}

fn subject_in(messages: &[ChatMessage]) -> &str {
    let question = &messages.last().expect("a question").content;
    let first_line = question.lines().next().expect("a subject");
    first_line.trim_start_matches("Subject: ")
}

impl Runtime {
    fn order(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Summarize { job, .. } => {
                    assert_eq!(self.job, None, "one job at a time");
                    assert!(job > self.last_job, "a new number");
                    self.last_job = job;
                    self.job = Some(job);
                    self.wants_model = true;
                }
                Effect::ReleaseModel => {
                    assert!(self.wants_model && self.job.is_none());
                    self.wants_model = false;
                }
                Effect::DeleteModel => assert!(!self.wants_model && !self.is_downloading),
                Effect::DownloadModel => {
                    assert!(!self.wants_model && !self.is_downloading);
                    self.is_downloading = true;
                    self.is_cancelled = false;
                }
                // These two do not wait for their turn
                Effect::StopSummary { job } => {
                    assert_eq!(self.job.take(), Some(job), "a job to stop");
                    self.stopped.insert(job);
                    continue;
                }
                Effect::CancelDownload => {
                    assert!(self.is_downloading);
                    self.is_cancelled = true;
                    continue;
                }
                other => panic!("{other:?}"),
            }
            self.waiting.push_back(effect);
        }
    }

    /// Goes on with the work.
    fn work(&mut self, dice: &mut Dice) {
        let event = match self.waiting.pop_front() {
            // A stopped job may still answer or not
            Some(Effect::Summarize { job, .. })
                if self.stopped.contains(&job) && dice.roll(3) > 0 =>
            {
                return;
            }
            Some(Effect::Summarize { job, messages }) => {
                let result = self.write(&messages, dice);
                Event::SummaryFinished { job, result }
            }
            Some(Effect::DownloadModel) => {
                self.is_deceived = false;
                match dice.roll(4) {
                    _ if self.has_file => Event::DownloadFinished(Ok(())),
                    _ if self.is_cancelled => Event::DownloadCancelled,
                    0 => {
                        self.has_file = true;
                        Event::DownloadFinished(Ok(()))
                    }
                    1 => Event::DownloadFinished(Err("No network".into())),
                    _ => {
                        self.waiting.push_front(Effect::DownloadModel);
                        Event::DownloadProgress { done: 1, total: 2 }
                    }
                }
            }
            Some(Effect::DeleteModel) => {
                self.is_deceived = false;
                self.is_loaded = false;
                let is_refused = dice.roll(2) == 0;
                self.has_file &= is_refused;
                let installed = self.has_file;
                Event::ModelChecked { installed }
            }
            Some(Effect::ReleaseModel) => {
                self.is_loaded = false;
                return;
            }
            _ => return,
        };
        self.events.push_back(event);
    }

    fn write(&mut self, messages: &[ChatMessage], dice: &mut Dice) -> Result<String, String> {
        if !self.is_loaded && !self.has_file {
            self.is_deceived = false;
            let installed = false;
            self.events.push_back(Event::ModelChecked { installed });
            return Err("No file".into());
        }
        self.is_loaded = true;
        match dice.roll(5) {
            0 => Err("No luck".into()),
            1 => Ok("<think>".into()),
            _ => Ok(format!("About {}.", subject_in(messages))),
        }
    }

    /// The next thing that the app hears.
    fn event(&mut self) -> Option<Event> {
        let event = self.events.pop_front()?;
        match &event {
            Event::SummaryFinished { job, .. } => {
                self.job.take_if(|it| it == job);
            }
            Event::DownloadFinished(_) | Event::DownloadCancelled => self.is_downloading = false,
            _ => {}
        }
        Some(event)
    }

    /// Another copy of the app deletes or downloads the model.
    fn change_file(&mut self) {
        self.has_file = !self.has_file;
        self.is_deceived = true;
    }

    fn is_quiet(&self) -> bool {
        self.waiting.is_empty() && self.events.is_empty()
    }
}

fn intent(dice: &mut Dice) -> Intent {
    let mail = |dice: &mut Dice| format!("acc_m{}", dice.roll(MAILS + 2));
    match dice.roll(18) {
        0..3 => Intent::SelectTab(Tab::Summary),
        3 => Intent::SelectTab(Tab::Inbox),
        4..6 => Intent::OpenThread(mail(dice)),
        6 => Intent::CloseThread,
        7..9 => Intent::RestartSummaries,
        9..13 => Intent::RetrySummary(mail(dice)),
        13 => Intent::CancelDownload,
        14..16 => Intent::DeleteModel,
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
    assert_eq!(is_loading, runtime.job.is_some(), "nobody waits for ever");
    assert_eq!(runtime.wants_model, is_loading, "memory is freed");
    let is_installed = *app.model().state() == ModelState::Installed;
    assert!(is_installed || items.is_empty(), "no list without a model");
    assert_eq!(app.can_delete_model(), is_installed && !is_loading);
    if runtime.is_quiet() && !runtime.is_deceived {
        assert_eq!(is_installed, runtime.has_file, "the card shows the truth");
    }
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
    let [mut runs, mut losses, mut refusals] = [0; 3];
    for seed in 0..400 {
        let mut dice = Dice(seed);
        let mut app = app(unread(MAILS as usize));
        let mut runtime = Runtime {
            has_file: dice.roll(2) == 0,
            ..Runtime::default()
        };
        let mut time: Clock = clock();
        let installed = runtime.has_file;
        runtime.order(app.receive(Event::ModelChecked { installed }, &time));
        for step in 0.. {
            time = later(&time, i64::from(dice.roll(45)));
            // In the end the user only looks on, and everything comes to rest
            let is_over = step > 400;
            if is_over && runtime.is_quiet() {
                break;
            }
            let effects = match dice.roll(if is_over { 8 } else { 12 }) {
                0..4 => {
                    runtime.work(&mut dice);
                    continue;
                }
                4..8 => {
                    let Some(event) = runtime.event() else {
                        continue;
                    };
                    let was_installed = app.can_delete_model() || runtime.wants_model;
                    if let Event::ModelChecked { installed } = event {
                        losses += u32::from(was_installed && !installed);
                        refusals += u32::from(!was_installed && installed);
                    }
                    app.receive(event, &time)
                }
                8 if dice.roll(6) == 0 => {
                    runtime.change_file();
                    continue;
                }
                _ => app.handle(intent(&mut dice), &time),
            };
            runtime.order(effects);
            check(&app, &runtime);
        }
        assert_eq!(runtime.job, None);
        runs += u32::from(runtime.last_job > 20);
    }
    // Or the test would only show that nothing happens
    println!("{runs} long runs, {losses} models lost, {refusals} not deleted");
    assert!(runs > 100 && losses > 50 && refusals > 50);
}
