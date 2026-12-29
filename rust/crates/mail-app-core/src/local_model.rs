//! The language model on this device: whether it is there and how it gets there.

use crate::Effect;
use mail_kernel::model::ModelFile;
use std::borrow::Cow;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelState {
    /// It is not known yet if the file is there.
    Checking,
    Missing,
    /// In bytes.
    Downloading {
        done: u64,
        total: u64,
    },
    Installed,
    /// Why the download failed, for the user. The current app writes "Błąd
    /// pobierania" above it.
    Failed(String),
}

/// What the card of the model shows, with the texts of the current app.
pub struct LocalModel {
    file: ModelFile,
    size: String,
    state: ModelState,
    is_cancelled: bool,
}

impl LocalModel {
    pub(crate) fn new(file: ModelFile) -> LocalModel {
        LocalModel {
            size: size_text(file.bytes),
            file,
            state: ModelState::Checking,
            is_cancelled: false,
        }
    }

    pub fn file(&self) -> &ModelFile {
        &self.file
    }

    pub fn state(&self) -> &ModelState {
        &self.state
    }

    /// The size of the file: "533 MB" or "1.3 GB".
    pub fn size(&self) -> &str {
        &self.size
    }

    /// The word at the right of the card.
    pub fn status(&self) -> Cow<'static, str> {
        match self.state {
            ModelState::Checking => "".into(),
            ModelState::Missing | ModelState::Failed(_) => "Pobierz".into(),
            ModelState::Downloading { .. } => {
                let percent = self.fraction() * 100.0;
                format!("{}%", percent.round()).into()
            }
            // It is the only one, so it is always in use
            ModelState::Installed => "● Aktywny".into(),
        }
    }

    /// How much of the download is done, from 0 to 1.
    pub fn progress(&self) -> Option<f32> {
        let is_downloading = matches!(self.state, ModelState::Downloading { .. });
        is_downloading.then(|| self.fraction() as f32)
    }

    pub fn can_download(&self) -> bool {
        matches!(self.state, ModelState::Missing | ModelState::Failed(_))
    }

    /// Only once: the download may need a moment to stop.
    pub fn can_cancel(&self) -> bool {
        matches!(self.state, ModelState::Downloading { .. }) && !self.is_cancelled
    }

    /// Asked before the model is deleted.
    pub fn delete_question(&self) -> String {
        let label = self.file.label;
        format!("Usunąć \"{label}\"? Można go pobrać ponownie.")
    }

    pub(crate) fn is_installed(&self) -> bool {
        self.state == ModelState::Installed
    }

    fn fraction(&self) -> f64 {
        match self.state {
            ModelState::Downloading { done, total } if total > 0 => {
                (done as f64 / total as f64).min(1.0)
            }
            _ => 0.0,
        }
    }

    /// The file was looked at, because somebody asked or because something went
    /// wrong with it.
    pub(crate) fn check_ended(&mut self, is_installed: bool) {
        self.state = match self.state {
            // It is older than the download, which finds out for itself
            ModelState::Downloading { .. } => return,
            _ if is_installed => ModelState::Installed,
            // It says why the model is not there
            ModelState::Failed(_) => return,
            _ => ModelState::Missing,
        };
    }

    pub(crate) fn start_download(&mut self) -> Option<Effect> {
        if !self.can_download() {
            return None;
        }
        self.is_cancelled = false;
        self.state = ModelState::Downloading {
            done: 0,
            total: self.file.bytes,
        };
        Some(Effect::DownloadModel)
    }

    pub(crate) fn cancel_download(&mut self) -> Option<Effect> {
        if !self.can_cancel() {
            return None;
        }
        self.is_cancelled = true;
        Some(Effect::CancelDownload)
    }

    pub(crate) fn download_goes_on(&mut self, done: u64, total: u64) {
        if matches!(self.state, ModelState::Downloading { .. }) {
            self.state = ModelState::Downloading { done, total };
        }
    }

    /// `None` when the download stopped because the user wanted it to.
    pub(crate) fn download_ended(&mut self, result: Option<Result<(), String>>) {
        if !matches!(self.state, ModelState::Downloading { .. }) {
            return;
        }
        self.state = match result {
            Some(Ok(())) => ModelState::Installed,
            Some(Err(_)) if self.is_cancelled => ModelState::Missing,
            Some(Err(message)) if message.trim().is_empty() => {
                ModelState::Failed("Pobieranie nie powiodło się".into())
            }
            Some(Err(message)) => ModelState::Failed(message),
            None => ModelState::Missing,
        };
    }

    pub(crate) fn delete(&mut self) -> Effect {
        self.state = ModelState::Missing;
        Effect::DeleteModel
    }
}

/// Decimal units and one place, a half rounded up.
fn size_text(bytes: u64) -> String {
    let megabytes = (bytes + 500_000) / 1_000_000;
    if megabytes < 1000 {
        return format!("{megabytes} MB");
    }
    let tenths = (megabytes + 50) / 100;
    format!("{}.{} GB", tenths / 10, tenths % 10)
}
