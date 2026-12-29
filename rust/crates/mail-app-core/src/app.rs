//! The state of the whole app and what changes it.

use crate::inbox::Inbox;
use crate::local_model::LocalModel;
use crate::summaries::{Phase, Summaries};
use crate::thread::{Reading, ThreadView};
use crate::{Effect, Event, Intent, Mailbox, ModelState, Tab};
use mail_kernel::dates::Clock;
use mail_kernel::links::link_to_open;
use mail_kernel::model::ModelFile;
use mail_kernel::types::Message;
use std::collections::HashMap;

pub struct App {
    user_email: String,
    tab: Tab,
    inbox: Inbox,
    /// By the id of the thread, the oldest message first.
    messages: HashMap<String, Vec<Message>>,
    reading: Option<Reading>,
    last_page: u64,
    summaries: Summaries,
    model: LocalModel,
}

impl App {
    pub fn new(mailbox: Mailbox, model: ModelFile, clock: &Clock) -> (App, Vec<Effect>) {
        let user_email = mailbox.user.email;
        let mut messages = mailbox.messages;
        for thread in messages.values_mut() {
            thread.sort_by_key(|it| it.created_at);
        }
        let app = App {
            tab: Tab::default(),
            inbox: Inbox::new(user_email.clone(), mailbox.threads, clock),
            user_email,
            messages,
            reading: None,
            last_page: 0,
            summaries: Summaries::default(),
            model: LocalModel::new(model),
        };
        (app, vec![Effect::CheckModel])
    }

    pub fn tab(&self) -> Tab {
        self.tab
    }

    pub fn inbox(&self) -> &Inbox {
        &self.inbox
    }

    /// The thread that is open in the Inbox tab. It stays open while the other
    /// tab is selected.
    pub fn thread(&self) -> ThreadView<'_> {
        let Some(reading) = &self.reading else {
            return ThreadView::Closed;
        };
        let Some(thread) = self.inbox.find(&reading.thread_id) else {
            return ThreadView::Failed;
        };
        let messages = self.messages_of(&reading.thread_id);
        ThreadView::Open(reading.show(thread, messages, &self.user_email))
    }

    pub fn summaries(&self) -> &Summaries {
        &self.summaries
    }

    pub fn model(&self) -> &LocalModel {
        &self.model
    }

    /// A model that is writing cannot be deleted.
    pub fn can_delete_model(&self) -> bool {
        self.model.is_installed() && !self.summaries.is_running()
    }

    /// What Back does. `None`: it leaves the app, which is up to the system.
    pub fn back(&self) -> Option<Intent> {
        match self.tab {
            Tab::Inbox => self.reading.as_ref().map(|_| Intent::CloseThread),
            Tab::Summary => Some(Intent::SelectTab(Tab::Inbox)),
        }
    }

    /// Tells the app the time, which changes the headings of the list when a
    /// new day begins. Costs next to nothing, so it belongs in every frame.
    pub fn tick(&mut self, clock: &Clock) {
        self.inbox.follow(clock);
    }

    pub fn handle(&mut self, intent: Intent, clock: &Clock) -> Vec<Effect> {
        self.tick(clock);
        match intent {
            Intent::SelectTab(tab) => {
                self.tab = tab;
                self.follow_model(clock)
            }
            Intent::ToggleBundle(key) => {
                self.inbox.toggle_bundle(key, clock);
                Vec::new()
            }
            Intent::OpenThread(id) => self.open_thread(id, clock),
            Intent::CloseThread => {
                self.reading = None;
                Vec::new()
            }
            Intent::OpenLink(url) => Vec::from_iter(link_to_open(&url).map(Effect::OpenUrl)),
            Intent::RestartSummaries if self.model.is_installed() => {
                self.summaries.start(&self.inbox, clock.now)
            }
            Intent::RetrySummary(id) => Vec::from_iter(self.summaries.retry(&id)),
            Intent::DownloadModel => Vec::from_iter(self.model.start_download()),
            Intent::CancelDownload => Vec::from_iter(self.model.cancel_download()),
            Intent::DeleteModel if self.can_delete_model() => {
                let mut effects = self.summaries.reset();
                effects.push(self.model.delete());
                effects
            }
            Intent::RestartSummaries | Intent::DeleteModel => Vec::new(),
        }
    }

    pub fn receive(&mut self, event: Event, clock: &Clock) -> Vec<Effect> {
        self.tick(clock);
        match event {
            Event::ModelChecked { installed } => {
                self.model.check_ended(installed);
                self.follow_model(clock)
            }
            Event::DownloadProgress { done, total } => {
                self.model.download_goes_on(done, total);
                Vec::new()
            }
            Event::DownloadFinished(result) => {
                self.model.download_ended(Some(result));
                self.follow_model(clock)
            }
            Event::DownloadCancelled => {
                self.model.download_ended(None);
                Vec::new()
            }
            Event::SummaryFinished { job, result } => {
                let summaries = &mut self.summaries;
                Vec::from_iter(summaries.finish(job, result, &self.inbox, clock.now))
            }
        }
    }

    /// Starts the run once the Summary tab was opened and the model is there,
    /// whichever comes last. Without a model there is no run.
    fn follow_model(&mut self, clock: &Clock) -> Vec<Effect> {
        let is_wanted = match self.summaries.phase() {
            Phase::Idle => self.tab == Tab::Summary,
            Phase::Selecting => true,
            Phase::Summarizing { .. } | Phase::Done => false,
        };
        match self.model.state() {
            ModelState::Installed if is_wanted => self.summaries.start(&self.inbox, clock.now),
            ModelState::Checking if is_wanted => {
                self.summaries.wait_for_model();
                Vec::new()
            }
            ModelState::Installed | ModelState::Checking => Vec::new(),
            ModelState::Missing | ModelState::Downloading { .. } | ModelState::Failed(_) => {
                self.summaries.reset()
            }
        }
    }

    fn open_thread(&mut self, id: String, clock: &Clock) -> Vec<Effect> {
        // In a wide window the list stays next to the thread, and a second tap
        // on its row must not load the page again
        if self.reading.as_ref().is_some_and(|it| it.thread_id == id) {
            return Vec::new();
        }
        self.last_page += 1;
        let messages = self.messages_of(&id);
        self.reading = Some(Reading::new(id.clone(), self.last_page, messages, clock));

        // The current app waits for Gmail before it does these two
        self.inbox.mark_as_read(&id);
        self.summaries.remove(&id, &self.inbox, clock.now)
    }

    fn messages_of(&self, thread_id: &str) -> &[Message] {
        self.messages.get(thread_id).map_or(&[], Vec::as_slice)
    }
}
