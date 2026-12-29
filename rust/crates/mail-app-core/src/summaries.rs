//! The summaries of the unread mail, written one after the other.

use crate::Effect;
use crate::inbox::Inbox;
use crate::models::EMPTY_ANSWER;
use jiff::{SignedDuration, Timestamp};
use mail_kernel::on_device::on_device_messages;
use mail_kernel::participants::sender_display_name;
use mail_kernel::summary::clean_summary;
use mail_kernel::types::Thread;
use std::collections::HashMap;

/// How many mails one run takes.
const RUN_LIMIT: usize = 20;

/// How long a summary is good for. After that it is written again.
const KEPT_FOR: SignedDuration = SignedDuration::from_hours(24);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// There was no run yet.
    #[default]
    Idle,
    /// The run begins as soon as it is known that the model is there.
    Selecting,
    /// The number is the place of the mail when the run began.
    Summarizing { number: usize, total: usize },
    /// A retry, or a mail that takes the place of one that was read, changes
    /// nothing about that.
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SummaryState {
    /// Being written, or waiting for that.
    Loading,
    Ready(String),
    /// Why there is no summary. It can be tried again.
    Failed(String),
}

/// A card of the Summary tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryItem {
    pub thread_id: String,
    pub sender: String,
    pub subject: String,
    pub state: SummaryState,
    snippet: String,
    number: usize,
}

#[derive(Default)]
pub struct Summaries {
    phase: Phase,
    banner: String,
    /// Also the queue: the first one that is loading comes next.
    items: Vec<SummaryItem>,
    /// The only job that may answer.
    job: Option<Job>,
    last_job: u64,
    kept: HashMap<String, Kept>,
    /// Since the last job, the model is in memory.
    holds_model: bool,
}

struct Job {
    number: u64,
    thread_id: String,
}

struct Kept {
    summary: String,
    since: Timestamp,
}

impl Summaries {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// What the app is doing. `None` when there is nothing to say.
    pub fn banner(&self) -> Option<&str> {
        Some(self.banner.as_str()).filter(|it| !it.is_empty())
    }

    pub fn items(&self) -> &[SummaryItem] {
        &self.items
    }

    /// Whether the model is writing.
    pub(crate) fn is_running(&self) -> bool {
        self.job.is_some()
    }

    /// A run is wanted, but it is not known yet if there is a model.
    pub(crate) fn wait_for_model(&mut self) {
        self.enter(Phase::Selecting);
    }

    /// As if there had been no run. What was written is kept.
    pub(crate) fn reset(&mut self) -> Vec<Effect> {
        let stopped = self.job.take().map(stop);
        self.items.clear();
        self.enter(Phase::Idle);
        stopped.into_iter().chain(self.release()).collect()
    }

    pub(crate) fn start(&mut self, inbox: &Inbox, now: Timestamp) -> Vec<Effect> {
        let stopped = self.job.take().map(stop);
        self.items.clear();
        self.take_unread(inbox, now);
        self.enter(Phase::Summarizing {
            number: 1,
            total: self.items.len(),
        });
        let next = self.go_on(inbox, now);
        stopped.into_iter().chain(next).collect()
    }

    pub(crate) fn retry(&mut self, thread_id: &str) -> Option<Effect> {
        let mut items = self.items.iter_mut();
        let item = items.find(|it| it.thread_id == thread_id)?;
        if !matches!(item.state, SummaryState::Failed(_)) {
            return None;
        }
        item.state = SummaryState::Loading;
        self.write_next()
    }

    /// The thread was read, so it has no place here any more.
    pub(crate) fn remove(&mut self, thread_id: &str, inbox: &Inbox, now: Timestamp) -> Vec<Effect> {
        let place = self.items.iter().position(|it| it.thread_id == thread_id);
        let Some(place) = place else {
            return Vec::new();
        };
        self.items.remove(place);
        // During a run the gap stays until its end
        if self.phase == Phase::Done {
            self.take_unread(inbox, now);
        }
        // Nobody waits for this one any more
        let job = self.job.take_if(|it| it.thread_id == thread_id);
        let stopped = job.map(stop);
        let next = self.go_on(inbox, now);
        stopped.into_iter().chain(next).collect()
    }

    pub(crate) fn finish(
        &mut self,
        number: u64,
        result: Result<String, String>,
        inbox: &Inbox,
        now: Timestamp,
    ) -> Option<Effect> {
        // An answer to any other job comes too late
        let job = self.job.take_if(|it| it.number == number)?;
        let summary = result.and_then(|raw| clean_summary(&raw).ok_or(EMPTY_ANSWER.into()));
        let state = match summary {
            Ok(summary) => {
                let kept = Kept {
                    summary: summary.clone(),
                    since: now,
                };
                self.kept.insert(job.thread_id.clone(), kept);
                SummaryState::Ready(summary)
            }
            Err(message) if message.trim().is_empty() => {
                SummaryState::Failed("Unknown error".into())
            }
            Err(message) => SummaryState::Failed(message),
        };
        let mut items = self.items.iter_mut();
        if let Some(item) = items.find(|it| it.thread_id == job.thread_id) {
            item.state = state;
        }
        self.go_on(inbox, now)
    }

    /// Gives the model the next mail. When all of them have had their turn, the
    /// run is over, and others take the places of those that were read meanwhile.
    fn go_on(&mut self, inbox: &Inbox, now: Timestamp) -> Option<Effect> {
        if self.next().is_none() {
            self.enter(Phase::Done);
            self.take_unread(inbox, now);
        }
        self.write_next()
    }

    /// Asks for the next summary, or frees the model when there is none.
    fn write_next(&mut self) -> Option<Effect> {
        if self.job.is_some() {
            return None;
        }
        let Some(item) = self.next() else {
            return self.release();
        };
        let messages = on_device_messages(&item.subject, &item.snippet);
        let thread_id = item.thread_id.clone();
        let number = item.number;
        if let Phase::Summarizing { total, .. } = self.phase {
            self.enter(Phase::Summarizing { number, total });
        }
        self.holds_model = true;
        self.last_job += 1;
        let job = self.last_job;
        self.job = Some(Job {
            number: job,
            thread_id,
        });
        Some(Effect::Summarize { job, messages })
    }

    fn release(&mut self) -> Option<Effect> {
        let held_model = std::mem::take(&mut self.holds_model);
        held_model.then_some(Effect::ReleaseModel)
    }

    fn next(&self) -> Option<&SummaryItem> {
        let mut items = self.items.iter();
        items.find(|it| it.state == SummaryState::Loading)
    }

    /// Adds the newest unread mails that are not in the list, as far as there
    /// is room for them.
    fn take_unread(&mut self, inbox: &Inbox, now: Timestamp) {
        let is_fresh = |kept: &Kept| now.duration_since(kept.since) < KEPT_FOR;
        self.kept.retain(|_, kept| is_fresh(kept));
        for thread in inbox.threads().iter().filter(|it| !it.is_read) {
            if self.items.len() == RUN_LIMIT {
                break;
            }
            if self.items.iter().all(|it| it.thread_id != thread.id) {
                self.items.push(self.item(thread));
            }
        }
    }

    fn item(&self, thread: &Thread) -> SummaryItem {
        let kept = self.kept.get(&thread.id);
        SummaryItem {
            thread_id: thread.id.clone(),
            sender: sender_display_name(&thread.participants),
            subject: thread.subject.clone(),
            state: kept.map_or(SummaryState::Loading, |it| {
                SummaryState::Ready(it.summary.clone())
            }),
            snippet: thread.snippet.clone(),
            number: self.items.len() + 1,
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.banner = match phase {
            Phase::Idle | Phase::Done => String::new(),
            Phase::Selecting => "Selecting most important emails…".into(),
            Phase::Summarizing { number, total } => format!("Summarizing {number} of {total}…"),
        };
    }
}

fn stop(job: Job) -> Effect {
    Effect::StopSummary { job: job.number }
}
