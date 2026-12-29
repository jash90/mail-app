//! The tests with a real model need a Qwen3.5 file and are off by default:
//!
//!   MAIL_LLM_MODEL=Qwen3.5-0.8B-Q4_K_M.gguf cargo test --release -p mail-llm --test engine -- --ignored

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use mail_kernel::chat::{ChatFormat, render_prompt};
use mail_kernel::model::Sampling;
use mail_kernel::on_device::on_device_messages;
use mail_llm::{Engine, Generated, LlmError, LoadOptions};

const PROMPT: &str = "<|im_start|>system\nStreszczasz wiadomości e-mail. Napisz po polsku jedno \
    lub dwa krótkie zdania. Użyj wyłącznie informacji z wiadomości.<|im_end|>\n<|im_start|>user\n\
    Temat: Faktura FT/0118 za hosting\nTreść: Dzień dobry, przesyłamy fakturę FT/0118 na kwotę \
    123,00 zł. Termin płatności to 14 dni.<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n";

const SAMPLING: Sampling = Sampling {
    temperature: 0.7,
    top_p: 0.9,
    top_k: 20,
    repeat_penalty: 1.1,
    seed: 11,
    max_tokens: 200,
};

fn load(path: &Path, gpu: bool, cancel: &AtomicBool) -> Result<Engine, LlmError> {
    let options = LoadOptions {
        gpu,
        ..LoadOptions::default()
    };
    Engine::load(path, &options, cancel)
}

fn generate(engine: &mut Engine, prompt: &str, sampling: &Sampling) -> Result<Generated, LlmError> {
    engine.generate(prompt, sampling, &AtomicBool::new(false), &mut |_| {})
}

/// A file with `content` that the test deletes itself.
fn file(name: &str, content: &[u8]) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mail-llm-{}-{name}", std::process::id()));
    fs::write(&path, content).unwrap();
    path
}

fn error_of(path: &Path) -> LlmError {
    load(path, true, &AtomicBool::new(false)).err().unwrap()
}

#[test]
fn a_file_that_is_no_model_is_an_error() {
    let missing = std::env::temp_dir().join("no-such-model.gguf");
    assert!(matches!(error_of(&missing), LlmError::Load(_)));

    let garbage = file("garbage.gguf", b"<html>Log in to the network</html>");
    let error = error_of(&garbage);
    fs::remove_file(garbage).unwrap();
    let LlmError::Load(reason) = error else {
        panic!("{error:?}");
    };
    // The words of llama.cpp, not only that it returned nothing.
    assert!(reason.contains("magic"), "{reason}");
}

#[test]
fn a_cancelled_load_does_not_even_look_at_the_file() {
    let missing = std::env::temp_dir().join("no-such-model.gguf");
    let error = load(&missing, true, &AtomicBool::new(true)).err().unwrap();
    assert!(matches!(error, LlmError::Cancelled), "{error:?}");
}

#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn a_model_works_on_the_gpu() {
    check(true);
}

#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn a_model_works_on_the_processor() {
    check(false);
}

#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn a_model_that_was_cut_off_is_an_error() {
    let mut start = Vec::new();
    let whole = fs::File::open(model()).unwrap();
    whole.take(30 << 20).read_to_end(&mut start).unwrap();
    let cut = file("cut.gguf", &start);
    let error = error_of(&cut);
    fs::remove_file(cut).unwrap();
    assert!(matches!(error, LlmError::Load(_)), "{error:?}");
}

/// llama.cpp used to abort in its exit handler. The test starts itself again,
/// because that can only be seen from outside.
#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn a_process_may_end_with_a_model_in_memory() {
    const IS_CHILD: &str = "MAIL_LLM_CHILD";
    if std::env::var_os(IS_CHILD).is_some() {
        let mut engine = load(&model(), true, &AtomicBool::new(false)).unwrap();
        generate(&mut engine, PROMPT, &SAMPLING).unwrap();
        std::process::exit(0);
    }
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact"])
        .arg("a_process_may_end_with_a_model_in_memory")
        .env(IS_CHILD, "1")
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "{status}");
}

/// The mapped file is not part of it: the system can drop its pages and read
/// them again, but it cannot do that with a rearranged copy.
#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn weights_that_are_not_rearranged_take_no_memory_of_their_own() {
    // Each in a process of its own, because memory that was freed may stay with the process.
    const REPACK: &str = "MAIL_LLM_REPACK";
    let Ok(repack) = std::env::var(REPACK) else {
        let [with, without] = ["yes", "no"].map(|repack| {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "--nocapture"])
                .arg("weights_that_are_not_rearranged_take_no_memory_of_their_own")
                .env(REPACK, repack)
                .output()
                .unwrap();
            let output = String::from_utf8(output.stdout).unwrap();
            let mut words = output.split_whitespace().skip_while(|it| *it != "own:");
            words.nth(1).expect("a number").parse::<u64>().unwrap()
        });
        let file = fs::metadata(model()).unwrap().len();
        println!("{with} bytes with a rearranged copy, {without} without, the file has {file}");
        assert!(with > file / 2);
        assert!(without < file / 4);
        return;
    };
    let options = LoadOptions {
        gpu: false,
        repack: repack == "yes",
        ..LoadOptions::default()
    };
    let before = own_memory();
    let mut engine = Engine::load(&model(), &options, &AtomicBool::new(false)).unwrap();
    let answer = generate(&mut engine, PROMPT, &SAMPLING).unwrap();
    println!("own: {}", own_memory().saturating_sub(before));
    assert!(answer.text.contains("FT/0118"), "{}", answer.text);
}

/// Bytes that only this process has, without the pages of files.
#[cfg(target_vendor = "apple")]
fn own_memory() -> u64 {
    // SAFETY: zero is a valid value of every field, and the kernel fills in as much as V4 has.
    unsafe {
        let mut info: libc::rusage_info_v4 = std::mem::zeroed();
        let flavor = libc::RUSAGE_INFO_V4;
        let done = libc::proc_pid_rusage(libc::getpid(), flavor, (&raw mut info).cast());
        assert_eq!(done, 0);
        info.ri_phys_footprint
    }
}

#[cfg(not(target_vendor = "apple"))]
fn own_memory() -> u64 {
    let status = fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find_map(|it| it.strip_prefix("RssAnon:"));
    let kilobytes = line.unwrap().trim().trim_end_matches(" kB");
    kilobytes.parse::<u64>().unwrap() * 1024
}

fn model() -> PathBuf {
    std::env::var_os("MAIL_LLM_MODEL")
        .expect("MAIL_LLM_MODEL is the path of a GGUF file")
        .into()
}

fn check(gpu: bool) {
    let mut engine = load(&model(), gpu, &AtomicBool::new(false)).unwrap();
    let engine = &mut engine;
    let first = writes_a_summary(engine);
    repeats_itself_with_the_same_seed(engine, &first);
    stops_in_the_middle(engine);
    stops_while_it_reads(engine);
    // The cancelled answers have left nothing in the memory of the model.
    repeats_itself_with_the_same_seed(engine, &first);
    ignores_bytes_that_end_a_c_string(engine, &first);
    tells_when_an_answer_is_cut_off(engine);
    refuses_what_it_cannot_do(engine);
    knows_an_instruction_that_it_has_read(engine, gpu);
    stops_while_it_loads(gpu);
}

fn writes_a_summary(engine: &mut Engine) -> Generated {
    let mut pieces = Vec::new();
    let answer = engine
        .generate(PROMPT, &SAMPLING, &AtomicBool::new(false), &mut |text| {
            pieces.push(text.to_owned());
        })
        .unwrap();
    println!("{answer:?}");
    assert!(answer.finished);
    assert!(answer.text.contains("FT/0118"), "{}", answer.text);
    assert_eq!(pieces.concat(), answer.text);
    assert!(!answer.text.contains('\u{FFFD}'), "{}", answer.text);
    assert!(answer.prompt_tokens > 80 && answer.generated_tokens >= pieces.len());
    assert!(answer.first_text_ms <= answer.total_ms);
    answer
}

fn repeats_itself_with_the_same_seed(engine: &mut Engine, first: &Generated) {
    let again = generate(engine, PROMPT, &SAMPLING).unwrap();
    assert_eq!(again.text, first.text);
}

fn stops_in_the_middle(engine: &mut Engine) {
    let cancel = AtomicBool::new(false);
    let mut pieces = 0;
    let result = engine.generate(PROMPT, &SAMPLING, &cancel, &mut |_| {
        pieces += 1;
        cancel.store(pieces == 5, Ordering::Relaxed);
    });
    assert!(matches!(result, Err(LlmError::Cancelled)), "{result:?}");
    assert_eq!(pieces, 5);
}

fn stops_while_it_reads(engine: &mut Engine) {
    let long = PROMPT.replace("Treść:", &format!("Treść: {}", "Dzień dobry. ".repeat(300)));
    let result =
        cancelled_after_a_moment(|cancel| engine.generate(&long, &SAMPLING, cancel, &mut |_| {}));
    assert!(matches!(result, Err(LlmError::Cancelled)), "{result:?}");
}

/// Runs `job`, which has to take longer than 50 ms, and cancels it meanwhile.
fn cancelled_after_a_moment<T>(job: impl FnOnce(&AtomicBool) -> T) -> T {
    let cancel = AtomicBool::new(false);
    let start = Instant::now();
    let result = thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(50));
            cancel.store(true, Ordering::Relaxed);
        });
        job(&cancel)
    });
    println!("back after {:?}", start.elapsed());
    result
}

fn ignores_bytes_that_end_a_c_string(engine: &mut Engine, first: &Generated) {
    let answer = generate(engine, &PROMPT.replace("Temat", "Te\0mat"), &SAMPLING).unwrap();
    assert_eq!(answer.text, first.text);
}

fn tells_when_an_answer_is_cut_off(engine: &mut Engine) {
    let short = Sampling {
        max_tokens: 3,
        ..SAMPLING
    };
    let answer = generate(engine, PROMPT, &short).unwrap();
    assert!(!answer.finished);
    assert_eq!(answer.generated_tokens, 3);
}

fn refuses_what_it_cannot_do(engine: &mut Engine) {
    let too_long = "słowo ".repeat(5_000);
    let error = generate(engine, &too_long, &SAMPLING).unwrap_err();
    assert!(matches!(error, LlmError::PromptTooLong { .. }), "{error:?}");

    let error = generate(engine, "", &SAMPLING).unwrap_err();
    assert!(matches!(error, LlmError::Generate(_)), "{error:?}");

    let silent = Sampling {
        max_tokens: 0,
        ..SAMPLING
    };
    let error = generate(engine, PROMPT, &silent).unwrap_err();
    assert_eq!(error.to_string(), "Model zwrócił pustą odpowiedź");
}

/// All mail of one language gets the same one. The model must write what it
/// would have written after reading all of it.
fn knows_an_instruction_that_it_has_read(engine: &mut Engine, gpu: bool) {
    let format = ChatFormat {
        prefix: "",
        suffix: "<think>\n\n</think>\n\n",
    };
    let prompts = [
        (
            "Faktura FT/0118 za hosting",
            "Dzień dobry, przesyłamy fakturę FT/0118 na kwotę 123,00 zł. Termin płatności to 14 dni.",
        ),
        (
            "Spotkanie zespołu",
            "Cześć, spotkanie przenosimy ze środy na czwartek, godz. 14:00. Sala na drugim piętrze.",
        ),
        (
            "Your order has shipped",
            "Hi Anna, your order #4471 left our warehouse today. It will arrive on Tuesday.",
        ),
    ]
    .map(|(subject, content)| render_prompt(&on_device_messages(subject, content), &format));
    let [invoice, meeting, order] = [0, 1, 2];
    let texts = prompts.each_ref().map(|prompt| {
        let mut new_engine = load(&model(), gpu, &AtomicBool::new(false)).unwrap();
        generate(&mut new_engine, prompt, &SAMPLING).unwrap().text
    });
    println!("{texts:#?}");

    for (mail, known_tokens) in [
        (invoice, 0),
        (meeting, 128),
        (order, 0),
        (invoice, 128),
        (order, 128),
        (order, 128),
    ] {
        let answer = generate(engine, &prompts[mail], &SAMPLING).unwrap();
        assert_eq!(answer.text, texts[mail]);
        assert_eq!(answer.known_tokens, known_tokens, "{}", answer.text);
        assert!(answer.prompt_tokens > 128);
    }
}

fn stops_while_it_loads(gpu: bool) {
    let result = cancelled_after_a_moment(|cancel| load(&model(), gpu, cancel));
    assert!(matches!(result.err(), Some(LlmError::Cancelled)));
}
