//! The catalogue of models.

mod support;

use mail_app_core::models::{self, checked_answer};
use mail_app_core::{App, Mailbox};
use mail_kernel::chat::{ChatMessage, Role, render_prompt};
use mail_kernel::model::ModelFile;
use std::collections::HashSet;
use support::*;

fn model(id: &str) -> ModelFile {
    let mut all = models::ALL.into_iter();
    all.find(|it| it.id == id).expect("a model")
}

#[test]
fn a_file_is_pinned_to_a_commit_and_a_hash() {
    for model in models::ALL {
        let is_hex = |text: &str, length| {
            let digits = |c: char| matches!(c, '0'..='9' | 'a'..='f');
            text.len() == length && text.chars().all(digits)
        };
        assert!(is_hex(model.sha256, 64), "{}", model.id);
        let path = model.url.strip_prefix("https://huggingface.co/");
        let parts: Vec<&str> = path.expect("a file on Hugging Face").split('/').collect();
        let [_, repository, "resolve", commit, file] = parts[..] else {
            panic!("{}", model.url);
        };
        assert!(repository.ends_with("-GGUF"), "{}", model.url);
        assert!(is_hex(commit, 40), "{}", model.url);
        assert_eq!(file, model.file_name);
        assert!(file.ends_with(".gguf"));
        assert!(model.bytes > 500_000_000);
    }
    let count = |field: fn(&ModelFile) -> &'static str| {
        let all: HashSet<&str> = models::ALL.iter().map(field).collect();
        all.len()
    };
    assert_eq!(models::ALL.len(), 4);
    for field in [
        |it: &ModelFile| it.id,
        |it: &ModelFile| it.label,
        |it: &ModelFile| it.file_name,
        |it: &ModelFile| it.sha256,
    ] {
        assert_eq!(count(field), 4);
    }
}

#[test]
fn a_prompt_ends_where_the_answer_begins() {
    let messages = [ChatMessage {
        role: Role::User,
        content: "Hej".into(),
    }];
    let turns = "<|im_start|>user\nHej<|im_end|>\n<|im_start|>assistant\n";
    for (id, prefix, suffix) in [
        ("qwen35-0.8b", "", "<think>\n\n</think>\n\n"),
        ("qwen35-2b", "", "<think>\n\n</think>\n\n"),
        ("lfm3-1.7b", "<|startoftext|>", "<think></think>"),
        ("bielik-1.5b", "", ""),
    ] {
        assert_eq!(
            render_prompt(&messages, &model(id).format),
            format!("{prefix}{turns}{suffix}")
        );
    }
}

#[test]
fn sizes_read_as_in_the_current_app() {
    for (id, size) in [
        ("qwen35-0.8b", "533 MB"),
        ("lfm3-1.7b", "1.1 GB"),
        ("qwen35-2b", "1.3 GB"),
        ("bielik-1.5b", "1.7 GB"),
    ] {
        assert_eq!(size_of(model(id)), size);
    }
    // `toFixed` rounds a half up
    for (megabytes, size) in [(999, "999 MB"), (1000, "1.0 GB"), (1250, "1.3 GB")] {
        let model = ModelFile {
            bytes: megabytes * 1_000_000,
            ..models::DEFAULT_MODEL
        };
        assert_eq!(size_of(model), size);
    }
}

fn size_of(model: ModelFile) -> String {
    let empty: Mailbox = mailbox(Vec::new());
    App::new(empty, model, &clock()).0.model().size().to_owned()
}

/// LFM3 1.7B on `order-shipped` of the demo mailbox, cut off after 220 tokens.
const THOUGHT: &str = "Email is in Polish. Summarize in Polish, max 500 characters.\n\n\
    - Subject: Sklep Przykładowy – zamówienie wysłane\n- Content: Greeting to Janie, order";

#[test]
fn an_unfinished_thought_is_no_answer() {
    let answer =
        |id, text: &str, is_finished| checked_answer(&model(id), text.to_owned(), is_finished);
    for text in [THOUGHT, "Hm.</think>Dzień dobry Janie! Twoje"] {
        let refused = Err("Model zwrócił pustą odpowiedź".to_owned());
        assert_eq!(answer("lfm3-1.7b", text, false), refused);
    }
    assert_eq!(answer("lfm3-1.7b", "Gotowe.", true), Ok("Gotowe.".into()));

    // The others keep to the prompt. A long answer of theirs is cut later.
    for id in ["qwen35-0.8b", "qwen35-2b", "bielik-1.5b"] {
        assert_eq!(answer(id, "Za długie", false), Ok("Za długie".into()));
    }
}
