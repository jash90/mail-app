//! What the app knows about a language model before it is on the device.

use crate::chat::ChatFormat;

/// How the next piece of text is picked from what the model proposes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sampling {
    pub temperature: f32,
    pub top_p: f32,
    pub top_k: i32,
    pub repeat_penalty: f32,
    pub seed: u32,
    pub max_tokens: u32,
}

/// A GGUF file the user may download.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelFile {
    pub id: &'static str,
    pub label: &'static str,
    pub file_name: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    /// Lowercase hexadecimal.
    pub sha256: &'static str,
    pub license: &'static str,
    pub format: ChatFormat,
    pub sampling: Sampling,
}
