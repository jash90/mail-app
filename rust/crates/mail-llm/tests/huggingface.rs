//! The whole way of a model, with the real server and 1.2 MB. Off by default:
//!
//!   cargo test -p mail-llm --test huggingface -- --ignored

use std::fs;
use std::sync::atomic::AtomicBool;

use mail_kernel::chat::ChatFormat;
use mail_kernel::model::{ModelFile, Sampling};
use mail_llm::{Engine, LoadOptions, download, is_installed, remove};

/// Tells children's stories, badly.
const STORIES: ModelFile = ModelFile {
    id: "stories",
    label: "Stories 260K",
    file_name: "stories260K.gguf",
    url: "https://huggingface.co/ggml-org/tiny-llamas/resolve/\
          99dd1a73db5a37100bd4ae633f4cfce6560e1567/stories260K.gguf",
    bytes: 1_185_376,
    sha256: "047bf46455a544931cff6fef14d7910154c56afbc23ab1c5e56a72e69912c04b",
    license: "unknown",
    format: ChatFormat {
        prefix: "",
        suffix: "",
    },
    sampling: Sampling {
        temperature: 0.0,
        top_p: 1.0,
        top_k: 0,
        repeat_penalty: 1.0,
        seed: 1,
        max_tokens: 40,
    },
};

#[test]
#[ignore = "needs the network"]
fn a_model_is_downloaded_resumed_and_run() {
    let dir = std::env::temp_dir().join(format!("mail-llm-stories-{}", std::process::id()));
    let cancel = AtomicBool::new(false);

    let path = download(&STORIES, &dir, &cancel, &mut |_, _| {}).unwrap();
    assert!(is_installed(&dir, &STORIES));

    // As if the connection had broken in the middle.
    let content = fs::read(&path).unwrap();
    remove(&dir, &STORIES).unwrap();
    fs::write(dir.join("stories260K.gguf.part"), &content[..400_000]).unwrap();
    let mut least = u64::MAX;
    download(&STORIES, &dir, &cancel, &mut |done, _| {
        least = least.min(done);
    })
    .unwrap();
    assert!(is_installed(&dir, &STORIES));
    assert_eq!(least, 400_000);

    let mut engine = Engine::load(&path, &LoadOptions::default(), &cancel).unwrap();
    let prompt = "Once upon a time";
    let story = engine
        .generate(prompt, &STORIES.sampling, &cancel, &mut |_| {})
        .unwrap();
    println!("{prompt}{}", story.text);
    assert!(story.text.contains("there was"), "{}", story.text);

    drop(engine);
    remove(&dir, &STORIES).unwrap();
    fs::remove_dir(&dir).unwrap();
}
