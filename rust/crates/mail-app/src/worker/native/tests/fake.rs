//! A model that does what its prompt says and keeps a diary.

use crate::worker::native::runner::{Load, Writer};
use mail_kernel::model::Sampling;
use mail_llm::{Generated, LlmError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// What has happened to the model, in order.
#[derive(Clone, Default)]
pub struct Diary(Arc<Mutex<Vec<String>>>);

impl Diary {
    pub fn add(&self, entry: impl Into<String>) {
        self.0.lock().unwrap().push(entry.into());
    }

    pub fn entries(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }

    pub fn wait_for(&self, entry: &str) {
        let start = Instant::now();
        while !self.entries().iter().any(|it| it == entry) {
            assert!(start.elapsed() < super::PATIENCE, "{:?}", self.entries());
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Fails without a file, like mail-llm.
    pub fn load_file(self) -> Load {
        let mut load = self.load();
        Box::new(move |path, cancel| {
            if !path.is_file() {
                return Err(LlmError::Load("no file".into()));
            }
            load(path, cancel)
        })
    }

    /// Loads a model that writes into this diary, whether there is a file or not.
    pub fn load(self) -> Load {
        Box::new(move |path, _| {
            let folder = path.parent().and_then(Path::file_name).unwrap();
            let name = path.file_name().unwrap();
            self.add(format!("load {}", Path::new(folder).join(name).display()));
            Ok(Box::new(FakeModel {
                file: path.exists().then(|| path.to_owned()),
                diary: self.clone(),
            }))
        })
    }
}

struct FakeModel {
    file: Option<PathBuf>,
    diary: Diary,
}

impl Writer for FakeModel {
    /// Answers with the prompt, unless one of these words stands in it.
    fn write(
        &mut self,
        prompt: &str,
        sampling: &Sampling,
        cancel: &AtomicBool,
    ) -> Result<Generated, LlmError> {
        self.diary.add(format!("write {}", sampling.seed));
        if prompt.contains("panic") {
            panic!("as the prompt says");
        }
        if prompt.contains("fail") {
            return Err(LlmError::Generate("as the prompt says".into()));
        }
        while prompt.contains("for ever") {
            if cancel.load(Ordering::Relaxed) {
                self.diary.add("stop");
                return Err(LlmError::Cancelled);
            }
            thread::sleep(Duration::from_millis(1));
        }
        if prompt.contains("deaf") {
            self.diary.wait_for("wake up");
        }
        Ok(Generated {
            text: prompt.to_owned(),
            prompt_tokens: 1,
            known_tokens: 0,
            generated_tokens: 1,
            first_text_ms: 1,
            total_ms: 1,
            finished: !prompt.contains("too long"),
        })
    }
}

impl Drop for FakeModel {
    /// Windows does not delete a file that is in use.
    fn drop(&mut self) {
        let is_late = self.file.as_ref().is_some_and(|it| !it.exists());
        self.diary
            .add(if is_late { "free too late" } else { "free" });
    }
}
