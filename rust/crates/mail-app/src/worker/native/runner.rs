//! The thread that does the slow work, one effect after the other.

use super::outbox::Outbox;
use mail_app_core::models::checked_answer;
use mail_app_core::{Effect, Event};
use mail_kernel::chat::{ChatMessage, render_prompt};
use mail_kernel::model::{ModelFile, Sampling};
use mail_llm::{Engine, Generated, LlmError, download, is_installed, model_path, remove};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

pub struct Task {
    pub effect: Effect,
    /// Raised when nobody wants the result any more.
    pub cancel: Arc<AtomicBool>,
}

impl Task {
    /// The answer after something that should never happen. Without one the app
    /// would wait for ever. It has its own words for an error without a text.
    pub fn failed(&self) -> Option<Event> {
        let message = String::new();
        match self.effect {
            Effect::CheckModel => Some(Event::ModelChecked { installed: false }),
            Effect::DownloadModel => Some(Event::DownloadFinished(Err(message))),
            Effect::Summarize { job, .. } => {
                let result = Err(message);
                Some(Event::SummaryFinished { job, result })
            }
            _ => None,
        }
    }
}

/// A model in memory. Most tests have one that only pretends.
pub trait Writer {
    fn write(
        &mut self,
        prompt: &str,
        sampling: &Sampling,
        cancel: &AtomicBool,
    ) -> Result<Generated, LlmError>;
}

impl Writer for Engine {
    fn write(
        &mut self,
        prompt: &str,
        sampling: &Sampling,
        cancel: &AtomicBool,
    ) -> Result<Generated, LlmError> {
        self.generate(prompt, sampling, cancel, &mut |_| {})
    }
}

pub type Load = Box<dyn FnMut(&Path, &AtomicBool) -> Result<Box<dyn Writer>, LlmError> + Send>;

pub struct Runner {
    /// Of the models.
    pub dir: PathBuf,
    pub model: ModelFile,
    pub load: Load,
    /// Stays between two jobs, because loading takes about a second.
    pub engine: Option<Box<dyn Writer>>,
    /// How long it stays when no job comes.
    pub rest: Duration,
    /// When the engine had its last one.
    pub last_job: Instant,
    pub outbox: Arc<Outbox>,
}

impl Runner {
    /// Returns when everything is done and no more tasks can come.
    pub fn run(mut self, tasks: Receiver<Task>) {
        while let Some(task) = self.next(&tasks) {
            let result = catch_unwind(AssertUnwindSafe(|| self.perform(&task)));
            let answer = result.unwrap_or_else(|_| {
                // Nobody knows what the panic has left of it.
                self.engine = None;
                task.failed()
            });
            if let Some(event) = answer {
                self.outbox.send(event);
            }
        }
    }

    /// Waits for the next task, but does not keep the model in memory for ever.
    /// The app releases it after the last mail. In the background, though, a
    /// phone draws no frames, and the app neither hears of an answer nor asks
    /// for anything.
    fn next(&mut self, tasks: &Receiver<Task>) -> Option<Task> {
        if self.engine.is_some() {
            let left = self.rest.saturating_sub(self.last_job.elapsed());
            match tasks.recv_timeout(left) {
                Ok(task) => return Some(task),
                Err(RecvTimeoutError::Timeout) => self.engine = None,
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
        tasks.recv().ok()
    }

    fn perform(&mut self, task: &Task) -> Option<Event> {
        if task.cancel.load(Ordering::Relaxed) {
            return match task.effect {
                // The delete before it has failed.
                Effect::DownloadModel if self.has_file() => Some(Event::DownloadFinished(Ok(()))),
                Effect::DownloadModel => Some(Event::DownloadCancelled),
                _ => None,
            };
        }
        match &task.effect {
            Effect::CheckModel => Some(self.checked()),
            Effect::DownloadModel => Some(self.download(&task.cancel)),
            Effect::Summarize { job, messages } => self.summarize(*job, messages, &task.cancel),
            Effect::ReleaseModel => {
                self.engine = None;
                None
            }
            Effect::DeleteModel => {
                // Windows does not delete a file that is in use.
                self.engine = None;
                if let Err(error) = remove(&self.dir, &self.model) {
                    log::error!("the model was not deleted: {error:?}");
                }
                Some(self.checked())
            }
            // These never come here.
            Effect::CancelDownload | Effect::StopSummary { .. } | Effect::OpenUrl(_) => None,
        }
    }

    fn has_file(&self) -> bool {
        is_installed(&self.dir, &self.model)
    }

    fn checked(&self) -> Event {
        let installed = self.has_file();
        Event::ModelChecked { installed }
    }

    fn download(&self, cancel: &AtomicBool) -> Event {
        let result = download(&self.model, &self.dir, cancel, &mut |done, total| {
            self.outbox.send(Event::DownloadProgress { done, total });
        });
        match result {
            Ok(_) => Event::DownloadFinished(Ok(())),
            Err(LlmError::Cancelled) => Event::DownloadCancelled,
            Err(error) => Event::DownloadFinished(Err(error.to_string())),
        }
    }

    fn summarize(
        &mut self,
        job: u64,
        messages: &[ChatMessage],
        cancel: &AtomicBool,
    ) -> Option<Event> {
        let result = self.write(job, messages, cancel);
        self.last_job = Instant::now();
        let result = match result {
            Ok(answer) => checked_answer(&self.model, answer.text, answer.finished),
            Err(LlmError::Cancelled) => return None,
            Err(error) => Err(error.to_string()),
        };
        Some(Event::SummaryFinished { job, result })
    }

    fn write(
        &mut self,
        job: u64,
        messages: &[ChatMessage],
        cancel: &AtomicBool,
    ) -> Result<Generated, LlmError> {
        let prompt = render_prompt(messages, &self.model.format);
        let sampling = Sampling {
            // With the same seed a retry would end in the same empty answer.
            seed: self.model.sampling.seed.wrapping_add(job as u32),
            ..self.model.sampling
        };
        self.engine(cancel)?.write(&prompt, &sampling, cancel)
    }

    /// Loads the model if it is not in memory.
    fn engine(&mut self, cancel: &AtomicBool) -> Result<&mut dyn Writer, LlmError> {
        if self.engine.is_none() {
            let path = model_path(&self.dir, &self.model);
            let loaded = (self.load)(&path, cancel);
            // Another copy of the app or the user may have deleted it. An app
            // that knows offers it again.
            if loaded.is_err() && !self.has_file() {
                self.outbox.send(self.checked());
            }
            self.engine = Some(loaded?);
        }
        Ok(self.engine.as_deref_mut().expect("it was loaded"))
    }
}
