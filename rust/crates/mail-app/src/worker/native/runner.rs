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
use std::sync::mpsc::Receiver;

pub struct Task {
    pub effect: Effect,
    /// Raised when nobody wants the result any more.
    pub cancel: Arc<AtomicBool>,
}

impl Task {
    /// The answer after something that should never happen. Without one the app
    /// would wait for ever.
    pub fn failed(&self) -> Option<Event> {
        let message = "Błąd wewnętrzny. Spróbuj ponownie.".to_owned();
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
    pub outbox: Arc<Outbox>,
}

impl Runner {
    /// Returns when everything is done and no more tasks can come.
    pub fn run(mut self, tasks: Receiver<Task>) {
        for task in tasks {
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

    fn perform(&mut self, task: &Task) -> Option<Event> {
        if task.cancel.load(Ordering::Relaxed) {
            let is_download = task.effect == Effect::DownloadModel;
            return is_download.then_some(Event::DownloadCancelled);
        }
        match &task.effect {
            Effect::CheckModel => {
                let installed = is_installed(&self.dir, &self.model);
                Some(Event::ModelChecked { installed })
            }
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
                    log::error!("the model is still there: {error:?}");
                }
                None
            }
            // These never come here.
            Effect::CancelDownload | Effect::StopSummary { .. } | Effect::OpenUrl(_) => None,
        }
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
        let result = match self.write(job, messages, cancel) {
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
        let engine = match &mut self.engine {
            Some(engine) => engine,
            none => none.insert((self.load)(&model_path(&self.dir, &self.model), cancel)?),
        };
        let prompt = render_prompt(messages, &self.model.format);
        let sampling = Sampling {
            // With the same seed a retry would end in the same empty answer.
            seed: self.model.sampling.seed.wrapping_add(job as u32),
            ..self.model.sampling
        };
        engine.write(&prompt, &sampling, cancel)
    }
}
