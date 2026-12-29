//! Runs a language model on the device and brings its file there. The only
//! crate that knows llama.cpp.

mod beginnings;
mod cpu;
mod download;
mod engine;
mod error;
mod logs;
mod utf8;
mod weights;

pub use download::{download, is_installed, model_path, remove};
pub use engine::{Engine, Generated, LoadOptions};
pub use error::LlmError;
