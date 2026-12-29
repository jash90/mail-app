//! Runs the model with mail-llm, on a thread of its own.

mod ending;
mod outbox;
mod runner;
#[cfg(test)]
mod tests;

use super::ModelWorker;
use mail_app_core::{Effect, Event};
use mail_kernel::model::ModelFile;
use mail_llm::{Engine, LoadOptions};
use outbox::Outbox;
use runner::{Load, Runner, Task};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SendError, Sender, channel};
use std::sync::{Arc, Weak};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

/// How long the model stays in memory without a job.
const REST: Duration = Duration::from_secs(30);

/// A phone has less memory to spare than time. In the mapped file the weights
/// belong to the system, which takes them back before it ends an app: 1.4 GB in
/// all in place of 2.6 GB, for about twice the time to read a prompt.
fn load_options() -> LoadOptions {
    LoadOptions {
        repack: cfg!(not(target_os = "android")),
        ..LoadOptions::default()
    }
}

/// The side of the window: it hands the effects to the thread and raises a flag
/// to call one off.
pub struct NativeWorker {
    tasks: Sender<Task>,
    /// Of the work that runs or waits. A task owns its flag, so a flag without
    /// an owner belongs to one that has ended.
    flags: Vec<(Work, Weak<AtomicBool>)>,
    outbox: Arc<Outbox>,
    /// `None` when the system has refused one.
    thread: Option<JoinHandle<()>>,
}

/// What can be called off.
#[derive(PartialEq)]
enum Work {
    Download,
    Summary(u64),
}

impl NativeWorker {
    pub fn new(data_dir: &Path, model: ModelFile, ctx: &egui::Context) -> NativeWorker {
        let load: Load = Box::new(|path, cancel| {
            let engine = Engine::load(path, &load_options(), cancel)?;
            Ok(Box::new(engine))
        });
        NativeWorker::with_engine(data_dir, model, ctx, load, REST)
    }

    fn with_engine(
        data_dir: &Path,
        model: ModelFile,
        ctx: &egui::Context,
        load: Load,
        rest: Duration,
    ) -> NativeWorker {
        let outbox = Arc::new(Outbox::new(ctx));
        let (tasks, waiting) = channel();
        let (dir, events) = (data_dir.join("models"), Arc::clone(&outbox));
        let thread = Builder::new().name("model".into()).spawn(move || {
            let runner = Runner {
                dir,
                model,
                load,
                engine: None,
                rest,
                last_job: Instant::now(),
                outbox: events,
            };
            runner.run(waiting);
        });
        if let Err(error) = &thread {
            log::error!("no thread for the model: {error}");
        }
        NativeWorker {
            tasks,
            flags: Vec::new(),
            outbox,
            thread: thread.ok(),
        }
    }

    fn call_off(&self, is_unwanted: impl Fn(&Work) -> bool) {
        for (work, flag) in &self.flags {
            if let Some(flag) = flag.upgrade()
                && is_unwanted(work)
            {
                flag.store(true, Ordering::Relaxed);
            }
        }
    }
}

impl ModelWorker for NativeWorker {
    fn run(&mut self, effect: Effect) {
        let work = match effect {
            Effect::CancelDownload => return self.call_off(|it| *it == Work::Download),
            Effect::StopSummary { job } => return self.call_off(|it| *it == Work::Summary(job)),
            Effect::OpenUrl(_) => return,
            Effect::DownloadModel => Some(Work::Download),
            Effect::Summarize { job, .. } => Some(Work::Summary(job)),
            Effect::CheckModel | Effect::DeleteModel | Effect::ReleaseModel => None,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        if let Some(work) = work {
            self.flags.retain(|(_, flag)| flag.strong_count() > 0);
            self.flags.push((work, Arc::downgrade(&cancel)));
        }
        // Without a thread nobody listens, and the task comes back.
        if let Err(SendError(task)) = self.tasks.send(Task { effect, cancel })
            && let Some(event) = task.failed()
        {
            self.outbox.send(event);
        }
    }

    fn take_events(&mut self) -> Vec<Event> {
        self.outbox.take()
    }
}

impl Drop for NativeWorker {
    fn drop(&mut self) {
        self.call_off(|_| true);
        // Nothing more can come, so the thread ends once it is through. A delete
        // that still waits is done, because the user has confirmed it.
        self.tasks = channel().0;
        if let Some(thread) = self.thread.take() {
            ending::wait_for(thread);
        }
    }
}
