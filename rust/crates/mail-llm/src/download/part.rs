//! The unfinished file on the disk and the hash of what it holds.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use mail_kernel::model::ModelFile;
use ring::digest::{Context, SHA256};

use crate::LlmError;

/// `<file>.part`. Keeps its bytes when a download stops, so that the next one can go on.
pub struct Part {
    path: PathBuf,
    file: File,
    hash: Context,
    length: u64,
}

impl Part {
    /// Opens or creates the part and hashes what is there.
    pub fn open(target: &Path, model: &ModelFile, cancel: &AtomicBool) -> Result<Part, LlmError> {
        let path = with_ending(target, "part");
        match fs::metadata(target) {
            // Copied here by hand, or the program ended before it could mark the
            // file. Hashing it is cheaper than downloading it again.
            Ok(file) if file.len() == model.bytes => {
                unless_missing(fs::rename(target, &path)).map_err(LlmError::File)?;
            }
            // Of an older version of the app. Its space may be needed.
            Ok(_) => unless_missing(fs::remove_file(target)).map_err(LlmError::File)?,
            Err(_) => {}
        }
        let mut part = Part {
            file: open_alone(&path)?,
            path,
            hash: Context::new(&SHA256),
            length: 0,
        };
        part.hash_existing(cancel)?;
        let is_wrong = part.length == model.bytes && part.hexadecimal_hash() != model.sha256;
        if part.length > model.bytes || is_wrong {
            part.start_over()?;
        }
        Ok(part)
    }

    fn hash_existing(&mut self, cancel: &AtomicBool) -> Result<(), LlmError> {
        let mut block = vec![0; 1 << 20];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(LlmError::Cancelled);
            }
            let length = self.file.read(&mut block).map_err(LlmError::File)?;
            if length == 0 {
                return Ok(());
            }
            self.hash.update(&block[..length]);
            self.length += length as u64;
        }
    }

    fn hexadecimal_hash(&self) -> String {
        let hash = self.hash.clone().finish();
        let digits = hash.as_ref().iter().map(|byte| format!("{byte:02x}"));
        digits.collect()
    }

    pub fn length(&self) -> u64 {
        self.length
    }

    pub fn append(&mut self, data: &[u8]) -> io::Result<()> {
        self.file.write_all(data)?;
        self.hash.update(data);
        self.length += data.len() as u64;
        Ok(())
    }

    pub fn start_over(&mut self) -> Result<(), LlmError> {
        self.file.set_len(0).map_err(LlmError::File)?;
        self.file.seek(SeekFrom::Start(0)).map_err(LlmError::File)?;
        self.hash = Context::new(&SHA256);
        self.length = 0;
        Ok(())
    }

    /// Turns the complete part into the model, or deletes it when the hash is wrong.
    pub fn finish(self, target: &Path, model: &ModelFile) -> Result<(), LlmError> {
        let hash = self.hexadecimal_hash();
        let Part { path, file, .. } = self;
        if hash != model.sha256 {
            log::error!("{path:?} has the hash {hash} instead of {}", model.sha256);
            drop(file);
            fs::remove_file(&path).map_err(LlmError::File)?;
            return Err(LlmError::WrongHash);
        }
        // Without it a power cut could leave the name and the mark, but not the contents.
        file.sync_all().map_err(LlmError::File)?;
        // Still locked, or `remove` could be faster.
        fs::rename(&path, target).map_err(LlmError::File)?;
        fs::write(mark(target), hash).map_err(LlmError::File)
    }
}

/// Opens or creates the part and keeps other copies of the app away from it.
fn open_alone(path: &Path) -> Result<File, LlmError> {
    loop {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(LlmError::File)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(LlmError::Busy),
            // Some file systems have no locks.
            Err(TryLockError::Error(error)) => log::warn!("cannot lock {path:?}: {error}"),
        }
        // `remove` may have been faster than the lock.
        if path.exists() {
            return Ok(file);
        }
    }
}

/// Holds the hash that `target` had when it was checked.
pub fn mark(target: &Path) -> PathBuf {
    with_ending(target, "sha256")
}

/// Deletes every file that a download may leave. The part stays when another
/// copy of the app is writing it.
pub fn remove(target: &Path) -> io::Result<()> {
    unless_missing(fs::remove_file(target))?;
    unless_missing(fs::remove_file(mark(target)))?;
    let path = with_ending(target, "part");
    // Holds the lock until the part is gone.
    let part = File::open(&path);
    let is_in_use = match &part {
        Ok(file) => matches!(file.try_lock(), Err(TryLockError::WouldBlock)),
        // If there is one a moment later, it is somebody else's.
        Err(error) => error.kind() == ErrorKind::NotFound,
    };
    if is_in_use {
        return Ok(());
    }
    unless_missing(fs::remove_file(path))
}

/// Another copy of the app may have been faster.
fn unless_missing(result: io::Result<()>) -> io::Result<()> {
    result.or_else(|error| match error.kind() {
        ErrorKind::NotFound => Ok(()),
        _ => Err(error),
    })
}

fn with_ending(target: &Path, ending: &str) -> PathBuf {
    let mut name = target.as_os_str().to_owned();
    name.push(".");
    name.push(ending);
    name.into()
}
