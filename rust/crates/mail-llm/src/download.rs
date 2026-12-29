//! Brings the file of a model to the device. An interrupted download goes on
//! where it stopped, and the file gets its name only after its hash was checked.

mod fetch;
mod part;
mod space;
#[cfg(test)]
mod tests;

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use mail_kernel::model::ModelFile;

use crate::LlmError;
use fetch::{Event, Transfer};
use part::Part;

/// Left free, so that the device does not run out of space.
const SPARE_BYTES: u64 = 100 << 20;

/// How often the download looks at `cancel` while it waits.
const TICK: Duration = Duration::from_millis(100);

/// How long a download puts up with a bad network. Tests have less time.
struct Patience {
    /// The longest silence of the server.
    silence: Duration,
    /// Pauses before the next attempt when a transfer breaks off. An attempt
    /// that brought something new starts the list again.
    pauses: &'static [Duration],
}

const PATIENCE: Patience = Patience {
    silence: Duration::from_secs(30),
    pauses: &[
        Duration::from_millis(500),
        Duration::from_secs(1),
        Duration::from_secs(2),
        Duration::from_secs(4),
        Duration::from_secs(8),
    ],
};

pub fn model_path(dir: &Path, model: &ModelFile) -> PathBuf {
    dir.join(model.file_name)
}

/// Whether the whole model is there and was checked. Reads no more than the
/// file's size and the mark beside it.
pub fn is_installed(dir: &Path, model: &ModelFile) -> bool {
    let path = model_path(dir, model);
    fs::metadata(&path).is_ok_and(|file| file.is_file() && file.len() == model.bytes)
        && fs::read_to_string(part::mark(&path)).is_ok_and(|hash| hash.trim() == model.sha256)
}

/// Deletes the model and what an unfinished download left of it. Drop an
/// [`crate::Engine`] that uses the file first: Windows deletes no open files.
pub fn remove(dir: &Path, model: &ModelFile) -> Result<(), LlmError> {
    for path in part::traces(&model_path(dir, model)) {
        match fs::remove_file(path) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(LlmError::File(error)),
            _ => {}
        }
    }
    Ok(())
}

/// Downloads `model` into `dir` and returns its path. `on_progress` gets the
/// bytes that are there and the bytes of the whole file, about ten times a
/// second. After an error or a cancel, the next call goes on with what is there.
pub fn download(
    model: &ModelFile,
    dir: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, LlmError> {
    download_with(&PATIENCE, model, dir, cancel, on_progress)
}

fn download_with(
    patience: &Patience,
    model: &ModelFile,
    dir: &Path,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(u64, u64),
) -> Result<PathBuf, LlmError> {
    let path = model_path(dir, model);
    if is_installed(dir, model) {
        on_progress(model.bytes, model.bytes);
        return Ok(path);
    }
    fs::create_dir_all(dir).map_err(LlmError::File)?;
    let part = Part::open(&path, model, cancel)?;
    on_progress(part.length(), model.bytes);
    let mut job = Job {
        reported: (Instant::now(), part.length()),
        part,
        model,
        cancel,
        on_progress,
    };
    require_space(dir, model.bytes - job.part.length())?;

    let mut pauses = patience.pauses.iter();
    // The most that was ever there. A server without ranges sends everything
    // again, and one that also breaks off each time must not go on for ever.
    let mut most = job.part.length();
    // A download that never got a byte ends at once, so that the user learns of a missing network.
    let mut is_moving = false;
    while job.part.length() < model.bytes {
        let result = job.attempt(patience.silence);
        if job.part.length() > most {
            most = job.part.length();
            pauses = patience.pauses.iter();
            is_moving = true;
        }
        match result {
            Ok(()) => {}
            Err(error) if is_moving && may_pass(&error) => {
                let Some(pause) = pauses.next() else {
                    return Err(error);
                };
                log::warn!("download stopped at {}: {error:?}", job.part.length());
                job.pause(*pause)?;
            }
            Err(error) => return Err(error),
        }
    }
    job.part.finish(&path, model)?;
    Ok(path)
}

struct Job<'a> {
    part: Part,
    model: &'a ModelFile,
    cancel: &'a AtomicBool,
    on_progress: &'a mut dyn FnMut(u64, u64),
    /// When and with how many bytes `on_progress` was called last.
    reported: (Instant, u64),
}

impl Job<'_> {
    /// One request, from the first missing byte on. It always starts at the
    /// address of the model: the one it leads to is valid for an hour only.
    fn attempt(&mut self, silence: Duration) -> Result<(), LlmError> {
        let from = self.part.length();
        let transfer = Transfer::start(self.model.url, from, silence)?;
        loop {
            self.go_on()?;
            self.report();
            match transfer.next(TICK) {
                None => {}
                Some(Event::Start { from, total }) => self.begin(from, total)?,
                Some(Event::Data(data)) => self.append(&data)?,
                Some(Event::End) => return self.end(),
                Some(Event::BadRange) if from > 0 => return self.part.start_over(),
                Some(Event::BadRange) => return Err(LlmError::Server(416)),
                Some(Event::Failed(error)) => return Err(error),
            }
        }
    }

    fn begin(&mut self, from: u64, total: Option<u64>) -> Result<(), LlmError> {
        // The server ignores conditions such as If-Range, so the size is the
        // only early sign that this is another file.
        if let Some(total) = total
            && total != self.model.bytes
        {
            return Err(self.wrong_size(total));
        }
        // The server may answer a request for the rest with the whole file.
        if from == 0 && self.part.length() > 0 {
            self.part.start_over()?;
        }
        if from != self.part.length() {
            return Err(LlmError::Network(format!("the answer starts at {from}")));
        }
        Ok(())
    }

    fn append(&mut self, data: &[u8]) -> Result<(), LlmError> {
        let length = self.part.length() + data.len() as u64;
        if length > self.model.bytes {
            return Err(self.wrong_size(length));
        }
        self.part.append(data).map_err(|error| self.file(error))
    }

    fn end(&self) -> Result<(), LlmError> {
        let length = self.part.length();
        if length < self.model.bytes {
            return Err(LlmError::Network(format!("the answer ended at {length}")));
        }
        Ok(())
    }

    /// Passes the progress on, unless it is the same or was passed on just now.
    fn report(&mut self) {
        let length = self.part.length();
        let (time, reported) = self.reported;
        let is_due = time.elapsed() >= TICK || length == self.model.bytes;
        if length != reported && is_due {
            self.reported = (Instant::now(), length);
            (self.on_progress)(length, self.model.bytes);
        }
    }

    fn pause(&self, time: Duration) -> Result<(), LlmError> {
        let start = Instant::now();
        while start.elapsed() < time {
            self.go_on()?;
            thread::sleep(TICK.min(time));
        }
        Ok(())
    }

    fn go_on(&self) -> Result<(), LlmError> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(LlmError::Cancelled);
        }
        Ok(())
    }

    fn wrong_size(&self, actual: u64) -> LlmError {
        LlmError::WrongSize {
            actual,
            expected: self.model.bytes,
        }
    }

    fn file(&self, error: io::Error) -> LlmError {
        match error.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => LlmError::NoSpace {
                needed: self.model.bytes - self.part.length(),
            },
            _ => LlmError::File(error),
        }
    }
}

fn require_space(dir: &Path, missing: u64) -> Result<(), LlmError> {
    let needed = missing + SPARE_BYTES;
    match space::free_bytes(dir) {
        Some(free) if missing > 0 && free < needed => Err(LlmError::NoSpace { needed }),
        _ => Ok(()),
    }
}

/// Whether the same request may succeed a moment later.
fn may_pass(error: &LlmError) -> bool {
    matches!(error, LlmError::Network(_) | LlmError::Server(429 | 500..))
}
