//! Measures one model on a list of prompts, with the code that runs in the app.
//!
//!   cargo run --release -p mail-llm --bin bench -- --model model.gguf --format qwen35 \
//!     --prompts prompts.json --seeds 11,22,33 --temperature 0.2 --top-p 0.9 --top-k 20 \
//!     --repeat-penalty 1.0 --max-tokens 220 --out result.json
//!
//! --prompts   JSON: [{"id": "...", "system": "...", "user": "..."}]
//! --format    qwen35, lfm3, chatml, or a JSON file {"prefix": "...", "suffix": "..."}
//! --cpu       leaves the GPU alone
//! --no-repack leaves the weights in the mapped file (`LoadOptions::repack`)
//! --threads   for the processor, by default what the app uses
//!
//! The first prompt runs once before the measurement and is not recorded. After
//! that the model knows the instruction, as it does in the app.

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use mail_kernel::chat::{ChatFormat, ChatMessage, Role, render_prompt};
use mail_kernel::model::Sampling;
use mail_llm::{Engine, LoadOptions};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
struct Prompt {
    id: String,
    #[serde(default)]
    system: String,
    user: String,
}

#[derive(Deserialize)]
struct FormatFile {
    prefix: String,
    suffix: String,
}

#[derive(Serialize)]
struct Report {
    model: PathBuf,
    gpu: bool,
    repack: bool,
    threads: Option<u32>,
    context: u32,
    temperature: f32,
    top_p: f32,
    top_k: i32,
    repeat_penalty: f32,
    max_tokens: u32,
    load_ms: u64,
    /// Highest resident memory. Counts the pages of the model file that are mapped.
    peak_rss_bytes: Option<u64>,
    /// What macOS charges to the process at most. Leaves out the mapped file.
    peak_footprint_bytes: Option<u64>,
    runs: Vec<Run>,
}

#[derive(Serialize)]
struct Run {
    id: String,
    seed: u32,
    first_text_ms: u64,
    total_ms: u64,
    /// The same two on the clock of the processor, for all threads together. On
    /// a busy machine they say more, but only with one thread: several burn time
    /// while they wait for each other.
    first_text_cpu_ms: Option<u64>,
    total_cpu_ms: Option<u64>,
    /// How often a page had to come from the disk. Many: the system is short of
    /// memory and has dropped parts of the mapped model.
    page_ins: Option<u64>,
    prompt_tokens: usize,
    known_tokens: usize,
    generated_tokens: usize,
    characters: usize,
    /// While writing, without the time to the first text.
    characters_per_second: f64,
    finished: bool,
    text: String,
    error: Option<String>,
}

fn main() -> Result<()> {
    let arguments = Arguments(std::env::args().skip(1).collect());
    let options = LoadOptions {
        gpu: !arguments.has("--cpu"),
        threads: arguments.find("--threads")?,
        repack: !arguments.has("--no-repack"),
        ..LoadOptions::default()
    };
    let sampling = Sampling {
        temperature: arguments.get("--temperature")?,
        top_p: arguments.get("--top-p")?,
        top_k: arguments.get("--top-k")?,
        repeat_penalty: arguments.get("--repeat-penalty")?,
        max_tokens: arguments.get("--max-tokens")?,
        seed: 0,
    };
    let model: PathBuf = arguments.get("--model")?;
    let out: PathBuf = arguments.get("--out")?;
    let format = chat_format(&arguments.get::<String>("--format")?)?;
    let seeds = arguments.get::<String>("--seeds")?;
    let seeds: Vec<u32> = seeds
        .split(',')
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()?;
    let prompts: Vec<Prompt> = json_file(&arguments.get::<String>("--prompts")?)?;

    let start = Instant::now();
    let mut engine = Engine::load(&model, &options, &AtomicBool::new(false))?;
    let load_ms = start.elapsed().as_millis() as u64;
    eprintln!("loaded in {load_ms} ms");

    if let Some(prompt) = prompts.first() {
        measure(&mut engine, prompt, &format, &sampling);
    }
    let mut runs = Vec::new();
    for prompt in &prompts {
        for &seed in &seeds {
            let run = measure(&mut engine, prompt, &format, &Sampling { seed, ..sampling });
            eprintln!(
                "{} seed {seed}: first text {} ms, total {} ms, {:.0} characters/s, {}",
                run.id,
                run.first_text_ms,
                run.total_ms,
                run.characters_per_second,
                run.error.as_deref().unwrap_or(&run.text)
            );
            runs.push(run);
        }
    }

    let (peak_rss_bytes, peak_footprint_bytes) = peak_memory();
    let report = Report {
        model,
        gpu: options.gpu,
        repack: options.repack,
        threads: options.threads,
        context: options.context,
        temperature: sampling.temperature,
        top_p: sampling.top_p,
        top_k: sampling.top_k,
        repeat_penalty: sampling.repeat_penalty,
        max_tokens: sampling.max_tokens,
        load_ms,
        peak_rss_bytes,
        peak_footprint_bytes,
        runs,
    };
    fs::write(out, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn measure(engine: &mut Engine, prompt: &Prompt, format: &ChatFormat, sampling: &Sampling) -> Run {
    let mut messages = vec![ChatMessage {
        role: Role::User,
        content: prompt.user.clone(),
    }];
    if !prompt.system.is_empty() {
        messages.insert(
            0,
            ChatMessage {
                role: Role::System,
                content: prompt.system.clone(),
            },
        );
    }
    let text = render_prompt(&messages, format);
    let mut run = Run {
        id: prompt.id.clone(),
        seed: sampling.seed,
        first_text_ms: 0,
        total_ms: 0,
        first_text_cpu_ms: None,
        total_cpu_ms: None,
        page_ins: None,
        prompt_tokens: 0,
        known_tokens: 0,
        generated_tokens: 0,
        characters: 0,
        characters_per_second: 0.0,
        finished: false,
        text: String::new(),
        error: None,
    };
    let before = Work::so_far();
    let mut at_first_text = None;
    let result = engine.generate(&text, sampling, &AtomicBool::new(false), &mut |_| {
        at_first_text = at_first_text.or_else(Work::so_far);
    });
    if let (Some(before), Some(after)) = (before, Work::so_far()) {
        run.first_text_cpu_ms = at_first_text.map(|it| it.cpu_ms - before.cpu_ms);
        run.total_cpu_ms = Some(after.cpu_ms - before.cpu_ms);
        run.page_ins = Some(after.page_ins - before.page_ins);
    }
    match result {
        Ok(answer) => {
            let writing_ms = (answer.total_ms - answer.first_text_ms).max(1);
            run.characters = answer.text.chars().count();
            run.characters_per_second = run.characters as f64 * 1000.0 / writing_ms as f64;
            run.first_text_ms = answer.first_text_ms;
            run.total_ms = answer.total_ms;
            run.prompt_tokens = answer.prompt_tokens;
            run.known_tokens = answer.known_tokens;
            run.generated_tokens = answer.generated_tokens;
            run.finished = answer.finished;
            run.text = answer.text;
        }
        // One bad answer is a result too and must not end the measurement.
        Err(error) => run.error = Some(error.to_string()),
    }
    run
}

fn chat_format(name: &str) -> Result<ChatFormat> {
    let (prefix, suffix) = match name {
        "chatml" => ("", ""),
        // Both models would think first. The closed block tells them that they have.
        "qwen35" => ("", "<think>\n\n</think>\n\n"),
        // Its file tells the tokenizer to leave out the start token.
        "lfm3" => ("<|startoftext|>", "<think></think>"),
        path => {
            let file: FormatFile = json_file(path)?;
            (&*file.prefix.leak(), &*file.suffix.leak())
        }
    };
    Ok(ChatFormat { prefix, suffix })
}

fn json_file<T: DeserializeOwned>(path: &str) -> Result<T> {
    let content = fs::read(path).map_err(|error| format!("{path}: {error}"))?;
    Ok(serde_json::from_slice(&content).map_err(|error| format!("{path}: {error}"))?)
}

struct Arguments(Vec<String>);

impl Arguments {
    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|argument| argument == name)
    }

    fn find<T: FromStr<Err: Error + 'static>>(&self, name: &str) -> Result<Option<T>> {
        let Some(index) = self.0.iter().position(|argument| argument == name) else {
            return Ok(None);
        };
        let value = self
            .0
            .get(index + 1)
            .ok_or(format!("{name} needs a value"))?;
        Ok(Some(value.parse()?))
    }

    fn get<T: FromStr<Err: Error + 'static>>(&self, name: &str) -> Result<T> {
        Ok(self.find(name)?.ok_or(format!("{name} is missing"))?)
    }
}

#[cfg(unix)]
fn usage() -> libc::rusage {
    // SAFETY: zero is a valid value of every field, and the call fills in the struct.
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &raw mut usage);
        usage
    }
}

/// What the process has done since its start.
#[derive(Clone, Copy)]
struct Work {
    /// Without the time that the system has spent for it.
    cpu_ms: u64,
    page_ins: u64,
}

impl Work {
    #[cfg(unix)]
    fn so_far() -> Option<Work> {
        let usage = usage();
        let time = usage.ru_utime;
        Some(Work {
            cpu_ms: time.tv_sec as u64 * 1000 + time.tv_usec as u64 / 1000,
            page_ins: usage.ru_majflt as u64,
        })
    }

    #[cfg(not(unix))]
    fn so_far() -> Option<Work> {
        None
    }
}

/// Resident memory and, on a Mac, the footprint, each at its highest.
#[cfg(unix)]
fn peak_memory() -> (Option<u64>, Option<u64>) {
    let usage = usage();
    // Apple counts bytes, the others kilobytes.
    let unit = if cfg!(target_vendor = "apple") {
        1
    } else {
        1024
    };
    (Some(usage.ru_maxrss as u64 * unit), peak_footprint())
}

#[cfg(not(unix))]
fn peak_memory() -> (Option<u64>, Option<u64>) {
    (None, None)
}

#[cfg(target_os = "macos")]
fn peak_footprint() -> Option<u64> {
    // SAFETY: zero is a valid value of every field, and the kernel fills in as much as V4 has.
    unsafe {
        let mut info: libc::rusage_info_v4 = std::mem::zeroed();
        let done =
            libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V4, (&raw mut info).cast());
        (done == 0).then_some(info.ri_lifetime_max_phys_footprint)
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn peak_footprint() -> Option<u64> {
    None
}
