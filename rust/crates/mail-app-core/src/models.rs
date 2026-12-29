//! The models that can summarize mail.

use mail_kernel::chat::ChatFormat;
use mail_kernel::model::{ModelFile, Sampling};

/// The one the app offers. The others lost against it: `docs/models.md`.
pub const DEFAULT_MODEL: ModelFile = QWEN35_2B;

pub const ALL: [ModelFile; 4] = [QWEN35_08B, LFM3_17B, QWEN35_2B, BIELIK_15B];

/// The same for all, so that they can be compared.
const SAMPLING: Sampling = Sampling {
    temperature: 0.2,
    top_p: 0.9,
    top_k: 20,
    repeat_penalty: 1.0,
    seed: 11,
    max_tokens: 256,
};

/// ChatML with the think block already closed.
const QWEN35_FORMAT: ChatFormat = ChatFormat {
    prefix: "",
    suffix: "<think>\n\n</think>\n\n",
};

pub const QWEN35_08B: ModelFile = ModelFile {
    id: "qwen35-0.8b",
    label: "Qwen 3.5 0.8B (Alibaba)",
    file_name: "Qwen3.5-0.8B-Q4_K_M.gguf",
    url: "https://huggingface.co/unsloth/Qwen3.5-0.8B-GGUF/resolve/\
          6ab461498e2023f6e3c1baea90a8f0fe38ab64d0/Qwen3.5-0.8B-Q4_K_M.gguf",
    bytes: 532_517_120,
    sha256: "bd258782e35f7f458f8aced1adc053e6e92e89bc735ba3be89d38a06121dc517",
    license: "Apache-2.0",
    format: QWEN35_FORMAT,
    sampling: SAMPLING,
};

/// Its licence is free of charge only for companies below 10 million dollars
/// of revenue a year.
pub const LFM3_17B: ModelFile = ModelFile {
    id: "lfm3-1.7b",
    label: "LFM3 1.7B (Liquid AI)",
    file_name: "LFM3-1.7B-Q4_K_M.gguf",
    url: "https://huggingface.co/LiquidAI/LFM3-1.7B-GGUF/resolve/\
          cd0c74c575b5c416f3011b5b4c298077f26ca8c2/LFM3-1.7B-Q4_K_M.gguf",
    bytes: 1_099_627_808,
    sha256: "3793e1e6e2266919d6e015287221b41100175a98eddaba92e111aed3b05c93c4",
    license: "LFM Open License v1.0",
    // The file asks llama.cpp not to add the first token
    format: ChatFormat {
        prefix: "<|startoftext|>",
        suffix: "<think></think>",
    },
    sampling: SAMPLING,
};

pub const QWEN35_2B: ModelFile = ModelFile {
    id: "qwen35-2b",
    label: "Qwen 3.5 2B (Alibaba)",
    file_name: "Qwen3.5-2B-Q4_K_M.gguf",
    url: "https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/\
          f6d5376be1edb4d416d56da11e5397a961aca8ae/Qwen3.5-2B-Q4_K_M.gguf",
    bytes: 1_280_835_840,
    sha256: "aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223",
    license: "Apache-2.0",
    format: QWEN35_FORMAT,
    sampling: SAMPLING,
};

/// The official file. Smaller ones by others have a broken tokenizer.
pub const BIELIK_15B: ModelFile = ModelFile {
    id: "bielik-1.5b",
    label: "Bielik 1.5B v3.0 (PL)",
    file_name: "Bielik-1.5B-v3.0-Instruct.Q8_0.gguf",
    url: "https://huggingface.co/speakleash/Bielik-1.5B-v3.0-Instruct-GGUF/resolve/\
          d3f43577b7b23c3e8a9671e1b35d26d74736277f/Bielik-1.5B-v3.0-Instruct.Q8_0.gguf",
    bytes: 1_699_568_288,
    sha256: "014fc8a22eb85c557e395476071bacd14dd8c8a69dedb96e5dd17e8bb7cee9c3",
    license: "Apache-2.0",
    format: ChatFormat {
        prefix: "",
        suffix: "",
    },
    sampling: SAMPLING,
};

pub(crate) const EMPTY_ANSWER: &str = "Model zwrócił pustą odpowiedź";

/// They think now and then although their prompt ends with a closed think
/// block, and then they do not mark where the thought begins.
const THINK_ANYWAY: [&str; 1] = [LFM3_17B.id];

/// The result of a job, for [`crate::Event::SummaryFinished`]. `is_finished`
/// is false when the model was cut off because its tokens ran out. What it had
/// written by then may be a thought, and the text does not show that.
pub fn checked_answer(
    model: &ModelFile,
    text: String,
    is_finished: bool,
) -> Result<String, String> {
    if is_finished || !THINK_ANYWAY.contains(&model.id) {
        Ok(text)
    } else {
        Err(EMPTY_ANSWER.into())
    }
}
