//! The worker against a web server on this machine and a model that only
//! pretends. The tests with a real model are in `tests/real_model.rs`.

mod ending;
mod fake;
#[allow(dead_code, reason = "mail-llm's own tests need the rest")]
#[path = "../../../../mail-llm/src/download/tests/server.rs"]
mod server;

use super::*;
use fake::Diary;
use mail_app_core::models::{DEFAULT_MODEL, LFM3_17B};
use mail_kernel::chat::{ChatMessage, Role, render_prompt};
use server::{Answer, Server};
use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, AtomicUsize};
use std::thread;
use std::time::{Duration, Instant};

/// For a machine that has a lot else to do.
const PATIENCE: Duration = Duration::from_secs(60);

const SIZE: u64 = 1_000_000;
/// The SHA-256 of [`content`].
const HASH: &str = "0249697a5f65f5530be96ae67bfc5091c0f0b8ebd91ff95cb82c88d035c39b62";

fn content() -> &'static [u8] {
    static CONTENT: LazyLock<Vec<u8>> =
        LazyLock::new(|| (0..250_000_u32).flat_map(u32::to_le_bytes).collect());
    &CONTENT
}

/// The app's model with the file of the server.
fn model(url: &'static str) -> ModelFile {
    ModelFile {
        file_name: "model.gguf",
        url,
        bytes: SIZE,
        sha256: HASH,
        ..DEFAULT_MODEL
    }
}

/// The private folder of the app: another one for each test, deleted at the end.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static NUMBER: AtomicU32 = AtomicU32::new(0);
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let name = format!("mail-worker-{}-{number}", std::process::id());
        Folder(std::env::temp_dir().join(name))
    }

    fn models(&self) -> usize {
        fs::read_dir(self.0.join("models")).map_or(0, Iterator::count)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn start(folder: &Folder, model: ModelFile, diary: &Diary) -> NativeWorker {
    let ctx = egui::Context::default();
    NativeWorker::with_engine(&folder.0, model, &ctx, diary.clone().load())
}

/// For tests that download nothing.
fn start_offline(folder: &Folder, diary: &Diary) -> NativeWorker {
    start(folder, model("http://127.0.0.1:1/model.gguf"), diary)
}

fn summarize(job: u64, text: &str) -> Effect {
    let messages = vec![ChatMessage {
        role: Role::User,
        content: text.to_owned(),
    }];
    Effect::Summarize { job, messages }
}

fn progress(done: u64) -> Event {
    Event::DownloadProgress { done, total: SIZE }
}

/// All events up to one that `is_last` accepts.
fn events_until(worker: &mut NativeWorker, is_last: impl Fn(&Event) -> bool) -> Vec<Event> {
    let start = Instant::now();
    let mut events = Vec::new();
    while !events.iter().any(&is_last) {
        assert!(start.elapsed() < PATIENCE, "only {events:?}");
        thread::sleep(Duration::from_millis(2));
        events.extend(worker.take_events());
    }
    events
}

/// The events in a few words, without the progress of downloads.
fn in_words(events: &[Event]) -> Vec<String> {
    let words = events.iter().filter_map(|event| {
        Some(match event {
            Event::DownloadProgress { .. } => return None,
            Event::ModelChecked { installed: true } => "there".into(),
            Event::ModelChecked { installed: false } => "missing".into(),
            Event::DownloadFinished(Ok(())) => "downloaded".into(),
            Event::DownloadFinished(Err(message)) => format!("no download: {message}"),
            Event::DownloadCancelled => "cancelled".into(),
            Event::SummaryFinished { job, result: Ok(_) } => format!("summary {job}"),
            Event::SummaryFinished {
                job,
                result: Err(message),
            } => format!("no summary {job}: {message}"),
        })
    });
    words.collect()
}

/// What comes of the work given so far. The thread does one thing after the
/// other, so nothing is missing once it has answered a check.
fn answers(worker: &mut NativeWorker) -> Vec<String> {
    worker.run(Effect::CheckModel);
    let is_check = |it: &Event| matches!(it, Event::ModelChecked { .. });
    let mut words = in_words(&events_until(worker, is_check));
    words.pop();
    words
}

/// Drops the worker and returns when its thread has ended.
fn end(worker: NativeWorker) {
    let thread = Arc::downgrade(&worker.outbox);
    let start = Instant::now();
    drop(worker);
    let waited = start.elapsed() >= Duration::from_secs(1);
    assert!(waited || thread.strong_count() == 0, "it does not wait");
    while thread.strong_count() > 0 {
        assert!(start.elapsed() < Duration::from_secs(20));
        thread::sleep(Duration::from_millis(2));
    }
}

fn range_from(byte: u64) -> Option<String> {
    Some(format!("bytes={byte}-"))
}

const LOAD: &str = "load models/model.gguf";

#[test]
fn effects_are_done_in_the_order_given() {
    let server = Server::start(content(), &[Answer::Good]);
    let folder = Folder::new();
    let mut worker = start(&folder, model(server.url), &Diary::default());
    for effect in [
        Effect::CheckModel,
        Effect::DownloadModel,
        Effect::CheckModel,
        summarize(1, "Faktura"),
        Effect::DeleteModel,
        Effect::CheckModel,
        Effect::DownloadModel,
        summarize(2, "Faktura"),
    ] {
        worker.run(effect);
    }
    let is_last = |it: &Event| matches!(it, Event::SummaryFinished { job: 2, .. });
    let expected = [
        "missing",
        "downloaded",
        "there",
        "summary 1",
        "missing",
        "downloaded",
        "summary 2",
    ];
    assert_eq!(in_words(&events_until(&mut worker, is_last)), expected);
}

#[test]
fn a_model_is_still_there_after_a_restart() {
    let server = Server::start(content(), &[Answer::Good]);
    let folder = Folder::new();
    let mut worker = start(&folder, model(server.url), &Diary::default());
    worker.run(Effect::DownloadModel);
    assert_eq!(answers(&mut worker), ["downloaded"]);
    assert!(folder.0.join("models/model.gguf").is_file());
    end(worker);

    let mut worker = start(&folder, model(server.url), &Diary::default());
    worker.run(Effect::CheckModel);
    let is_check = |it: &Event| matches!(it, Event::ModelChecked { .. });
    assert_eq!(in_words(&events_until(&mut worker, is_check)), ["there"]);
}

#[test]
fn a_cancelled_download_goes_on_where_it_stopped() {
    let server = Server::start(content(), &[Answer::SilentAfter(400_000), Answer::Good]);
    let folder = Folder::new();
    let mut worker = start(&folder, model(server.url), &Diary::default());

    worker.run(Effect::DownloadModel);
    events_until(&mut worker, |it| *it == progress(400_000));
    // The server says nothing more, and a download waits half a minute for it.
    let start = Instant::now();
    worker.run(Effect::CancelDownload);
    assert_eq!(answers(&mut worker), ["cancelled"]);
    assert!(start.elapsed() < Duration::from_secs(20));
    assert_eq!(server.requests(), [None]);

    worker.run(Effect::DownloadModel);
    assert_eq!(answers(&mut worker), ["downloaded"]);
    assert_eq!(server.requests(), [range_from(400_000)]);
}

#[test]
fn a_waiting_download_can_be_cancelled_and_the_next_one_is_not() {
    let server = Server::start(content(), &[Answer::Good]);
    let folder = Folder::new();
    let mut worker = start(&folder, model(server.url), &Diary::default());

    worker.run(summarize(1, "for ever"));
    worker.run(Effect::DownloadModel);
    worker.run(Effect::CancelDownload);
    worker.run(Effect::DownloadModel);
    worker.run(Effect::StopSummary { job: 1 });

    assert_eq!(answers(&mut worker), ["cancelled", "downloaded"]);
    assert_eq!(server.requests(), [None]);
}

#[test]
fn a_failed_download_tells_the_user_why() {
    let server = Server::start(content(), &[Answer::Status(404)]);
    let folder = Folder::new();
    let mut worker = start(&folder, model(server.url), &Diary::default());

    worker.run(Effect::DownloadModel);
    let why = "Serwer nie wydał pliku modelu (HTTP 404). Spróbuj ponownie później.";
    assert_eq!(answers(&mut worker), [format!("no download: {why}")]);
}

#[test]
fn a_download_that_nobody_looks_at_leaves_two_events() {
    let server = Server::start(content(), &[Answer::Good]);
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start(&folder, model(server.url), &diary);

    worker.run(Effect::DownloadModel);
    worker.run(summarize(1, "for ever"));
    diary.wait_for("write 12");
    let expected = [progress(SIZE), Event::DownloadFinished(Ok(()))];
    assert_eq!(worker.take_events(), expected);
    assert_eq!(worker.take_events(), []);
}

#[test]
fn only_the_newest_progress_is_kept_and_every_event_asks_for_a_frame() {
    let ctx = egui::Context::default();
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&requests);
    ctx.set_repaint_observer(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    let outbox = Outbox::new(&ctx);

    let events = [
        progress(1),
        progress(2),
        Event::DownloadCancelled,
        progress(3),
        progress(4),
        progress(5),
    ];
    for (count, event) in events.into_iter().enumerate() {
        outbox.send(event);
        assert_eq!(requests.load(Ordering::Relaxed), count + 1);
    }
    let kept = [progress(2), Event::DownloadCancelled, progress(5)];
    assert_eq!(outbox.take(), kept);
    outbox.send(progress(6));
    assert_eq!(outbox.take(), [progress(6)]);
}

#[test]
fn the_model_stays_in_memory_until_it_is_released() {
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start_offline(&folder, &diary);

    worker.run(summarize(1, "Faktura"));
    worker.run(summarize(2, "Zdjęcia"));
    worker.run(Effect::ReleaseModel);
    worker.run(summarize(3, "Ogród"));

    assert_eq!(
        answers(&mut worker),
        ["summary 1", "summary 2", "summary 3"]
    );
    // Each job has its own seed, or a retry would write the same once more.
    let expected = [LOAD, "write 12", "write 13", "free", LOAD, "write 14"];
    assert_eq!(diary.entries(), expected);
    end(worker);
    assert_eq!(diary.entries()[expected.len()..], ["free"]);
}

#[test]
fn the_model_gets_a_prompt_in_its_format_and_its_answer_is_passed_on() {
    let folder = Folder::new();
    let mut worker = start_offline(&folder, &Diary::default());

    let messages = [(Role::System, "Summarize."), (Role::User, "Faktura")];
    let messages = messages.map(|(role, content)| ChatMessage {
        role,
        content: content.into(),
    });
    let result = Ok(render_prompt(&messages, &DEFAULT_MODEL.format));
    worker.run(Effect::Summarize {
        job: 7,
        messages: messages.into(),
    });
    let is_answer = |it: &Event| matches!(it, Event::SummaryFinished { .. });
    let expected = Event::SummaryFinished { job: 7, result };
    assert_eq!(events_until(&mut worker, is_answer), [expected]);
}

#[test]
fn the_model_is_freed_before_its_file_is_deleted() {
    let server = Server::start(content(), &[Answer::Good]);
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start(&folder, model(server.url), &diary);

    worker.run(Effect::DownloadModel);
    worker.run(summarize(1, "Faktura"));
    worker.run(Effect::DeleteModel);
    assert_eq!(answers(&mut worker), ["downloaded", "summary 1"]);
    assert_eq!(diary.entries(), [LOAD, "write 12", "free"]);
    assert_eq!(folder.models(), 0);
}

#[test]
fn a_stopped_job_sends_nothing_and_makes_room_for_the_next() {
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start_offline(&folder, &diary);

    worker.run(summarize(1, "for ever"));
    diary.wait_for("write 12");
    worker.run(Effect::StopSummary { job: 1 });
    worker.run(summarize(2, "Faktura"));

    assert_eq!(answers(&mut worker), ["summary 2"]);
    assert_eq!(diary.entries(), [LOAD, "write 12", "stop", "write 13"]);
}

#[test]
fn a_stopped_job_that_still_waits_never_starts() {
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start_offline(&folder, &diary);

    worker.run(summarize(1, "for ever"));
    diary.wait_for("write 12");
    worker.run(summarize(2, "Faktura"));
    worker.run(Effect::StopSummary { job: 2 });
    worker.run(Effect::StopSummary { job: 1 });

    assert_eq!(answers(&mut worker), [""; 0]);
    assert_eq!(diary.entries(), [LOAD, "write 12", "stop"]);
}

#[test]
fn what_goes_wrong_reaches_the_app_as_a_text() {
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start_offline(&folder, &diary);
    worker.run(summarize(1, "fail"));
    worker.run(summarize(2, "Faktura"));
    let why = "no summary 1: Model przerwał pracę: as the prompt says";
    assert_eq!(answers(&mut worker), [why, "summary 2"]);
    assert_eq!(diary.entries(), [LOAD, "write 12", "write 13"]);

    // This one has mail-llm's own engine, but there is no file.
    let ctx = egui::Context::default();
    let mut worker = NativeWorker::new(&folder.0, model("http://127.0.0.1:1/"), &ctx);
    worker.run(summarize(3, "Faktura"));
    let answers = answers(&mut worker);
    let why = "no summary 3: Nie udało się wczytać modelu: ";
    assert!(answers[0].starts_with(why), "{answers:?}");
}

#[test]
fn a_thought_that_was_cut_off_is_no_summary() {
    let folder = Folder::new();
    let lfm3 = ModelFile {
        id: LFM3_17B.id,
        ..model("http://127.0.0.1:1/")
    };
    let mut worker = start(&folder, lfm3, &Diary::default());
    worker.run(summarize(1, "Faktura"));
    worker.run(summarize(2, "too long"));
    let why = "no summary 2: Model zwrócił pustą odpowiedź";
    assert_eq!(answers(&mut worker), ["summary 1", why]);
}

#[test]
fn after_a_panic_the_app_gets_an_error_and_the_next_job_a_new_model() {
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start_offline(&folder, &diary);
    worker.run(summarize(1, "panic"));
    worker.run(summarize(2, "Faktura"));
    let why = "no summary 1: Błąd wewnętrzny. Spróbuj ponownie.";
    assert_eq!(answers(&mut worker), [why, "summary 2"]);
    let expected = [LOAD, "write 12", "free", LOAD, "write 13"];
    assert_eq!(diary.entries(), expected);
}

#[test]
fn without_a_thread_nothing_waits_for_ever_either() {
    let ctx = egui::Context::default();
    let mut worker = NativeWorker {
        tasks: channel().0,
        flags: Vec::new(),
        outbox: Arc::new(Outbox::new(&ctx)),
        thread: None,
    };
    for effect in [
        Effect::CheckModel,
        Effect::DownloadModel,
        summarize(1, "Faktura"),
        Effect::ReleaseModel,
        Effect::DeleteModel,
    ] {
        worker.run(effect);
    }
    let expected = [
        "missing",
        "no download: Błąd wewnętrzny. Spróbuj ponownie.",
        "no summary 1: Błąd wewnętrzny. Spróbuj ponownie.",
    ];
    assert_eq!(in_words(&worker.take_events()), expected);
}
