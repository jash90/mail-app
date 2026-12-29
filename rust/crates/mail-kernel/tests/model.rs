//! The catalogue of models is made of constants.

use mail_kernel::chat::{ChatFormat, render_prompt};
use mail_kernel::model::{ModelFile, Sampling};

const MODEL: ModelFile = ModelFile {
    id: "small",
    label: "Small",
    file_name: "small.gguf",
    url: "https://example.com/small.gguf",
    bytes: 5_000_000_000,
    sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    license: "Apache-2.0",
    format: ChatFormat {
        prefix: "",
        suffix: "<think>\n\n</think>\n\n",
    },
    sampling: Sampling {
        temperature: 0.2,
        top_p: 0.9,
        top_k: 20,
        repeat_penalty: 1.0,
        seed: 11,
        max_tokens: 220,
    },
};

#[test]
fn a_model_brings_the_frame_of_its_prompt() {
    assert_eq!(
        render_prompt(&[], &MODEL.format),
        "<|im_start|>assistant\n<think>\n\n</think>\n\n"
    );
}
