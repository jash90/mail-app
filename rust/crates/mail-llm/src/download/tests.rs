mod server;

use std::sync::atomic::{AtomicU32, AtomicU64};

use mail_kernel::chat::ChatFormat;
use mail_kernel::model::Sampling;
use ring::digest::{SHA256, digest};

use super::*;
use server::{Answer, Server};

const SIZE: usize = 3_000_000;

/// Waits long for a server on a busy machine, but not between two attempts.
const HURRY: Patience = Patience {
    silence: Duration::from_secs(30),
    pauses: &[Duration::from_millis(10), Duration::from_millis(10)],
};

/// Three megabytes without a pattern that would hide a piece in the wrong place.
fn content() -> &'static [u8] {
    let mut state = 1_u32;
    let bytes: Vec<u8> = std::iter::repeat_with(|| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    })
    .take(SIZE)
    .collect();
    bytes.leak()
}

fn hash_of(content: &[u8]) -> &'static str {
    let hash = digest(&SHA256, content);
    let digits: String = hash.as_ref().iter().map(|b| format!("{b:02x}")).collect();
    digits.leak()
}

fn model(url: &'static str, content: &[u8]) -> ModelFile {
    ModelFile {
        id: "test",
        label: "Test",
        file_name: "model.gguf",
        url,
        bytes: content.len() as u64,
        sha256: hash_of(content),
        license: "none",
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
            max_tokens: 1,
        },
    }
}

/// A folder of its own for each test, deleted at the end.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        static NUMBER: AtomicU32 = AtomicU32::new(0);
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let name = format!("mail-llm-{}-{number}", std::process::id());
        Folder(std::env::temp_dir().join(name))
    }

    fn part(&self) -> PathBuf {
        self.0.join("model.gguf.part")
    }

    fn put(&self, name: &str, bytes: &[u8]) {
        fs::create_dir_all(&self.0).unwrap();
        fs::write(self.0.join(name), bytes).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(folder: &Folder, model: &ModelFile) -> Result<PathBuf, LlmError> {
    download_with(
        &HURRY,
        model,
        &folder.0,
        &AtomicBool::new(false),
        &mut |_, _| {},
    )
}

fn assert_installed(folder: &Folder, model: &ModelFile, content: &[u8]) {
    assert!(is_installed(&folder.0, model));
    assert!(fs::read(model_path(&folder.0, model)).unwrap() == content);
    assert!(!folder.part().exists());
}

fn range_from(byte: usize) -> Option<String> {
    Some(format!("bytes={byte}-"))
}

#[test]
fn a_full_download_reports_progress_and_marks_the_file() {
    let content = content();
    let server = Server::start(content, &[Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    assert!(!is_installed(&folder.0, &model));

    let mut progress = Vec::new();
    let start = Instant::now();
    let path = download_with(
        &HURRY,
        &model,
        &folder.0,
        &AtomicBool::new(false),
        &mut |done, total| progress.push((done, total)),
    );

    assert_eq!(path.unwrap(), folder.0.join("model.gguf"));
    assert_installed(&folder, &model, content);
    assert_eq!(server.requests(), [None]);
    assert_eq!(progress.first(), Some(&(0, SIZE as u64)));
    assert_eq!(progress.last(), Some(&(SIZE as u64, SIZE as u64)));
    assert!(progress.is_sorted());
    // Ten times a second, and the first and the last report.
    let ticks = start.elapsed().as_millis() / TICK.as_millis();
    assert!(progress.len() as u128 <= ticks + 2, "{}", progress.len());
}

#[test]
fn an_installed_model_is_not_downloaded_again() {
    let content = content();
    let server = Server::start(content, &[Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    run(&folder, &model).unwrap();
    server.requests();

    run(&folder, &model).unwrap();
    assert!(server.requests().is_empty());
}

#[test]
fn a_download_goes_on_after_the_part_that_is_there() {
    let content = content();
    let server = Server::start(content, &[Answer::Redirect, Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    folder.put("model.gguf.part", &content[..1_234_567]);

    run(&folder, &model).unwrap();

    assert_installed(&folder, &model, content);
    // The range has to survive the redirect to the storage server.
    assert_eq!(
        server.requests(),
        [range_from(1_234_567), range_from(1_234_567)]
    );
}

#[test]
fn a_server_without_ranges_sends_everything_again() {
    let content = content();
    let server = Server::start(content, &[Answer::WholeFile]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    folder.put("model.gguf.part", &content[..1_000]);

    run(&folder, &model).unwrap();
    assert_installed(&folder, &model, content);
}

#[test]
fn a_cut_connection_is_opened_again_where_it_broke() {
    let content = content();
    let answers = &[
        Answer::CutAfter(1_000_000),
        Answer::CutAfter(500_000),
        Answer::Good,
    ];
    let server = Server::start(content, answers);
    let (folder, model) = (Folder::new(), model(server.url, content));

    run(&folder, &model).unwrap();

    assert_installed(&folder, &model, content);
    assert_eq!(
        server.requests(),
        [None, range_from(1_000_000), range_from(1_500_000)]
    );
}

#[test]
fn a_connection_that_stays_broken_keeps_the_part() {
    let content = content();
    let server = Server::start(content, &[Answer::CutAfter(1_000_000), Answer::Status(503)]);
    let (folder, model) = (Folder::new(), model(server.url, content));

    let error = run(&folder, &model).unwrap_err();

    assert!(matches!(error, LlmError::Server(503)), "{error:?}");
    assert!(!is_installed(&folder.0, &model));
    assert_eq!(fs::metadata(folder.part()).unwrap().len(), 1_000_000);
    assert_eq!(server.requests().len(), 1 + HURRY.pauses.len());
}

#[test]
fn a_server_that_always_starts_again_and_breaks_off_is_given_up() {
    let content = content();
    let server = Server::start(content, &[Answer::WholeFileCutAfter(1_000_000)]);
    let (folder, model) = (Folder::new(), model(server.url, content));

    let error = run(&folder, &model).unwrap_err();
    assert!(matches!(error, LlmError::Network(_)), "{error:?}");
}

#[test]
fn a_silent_server_is_given_up() {
    let content = content();
    let server = Server::start(content, &[Answer::SilentAfter(0)]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    let impatient = Patience {
        silence: Duration::from_millis(300),
        ..HURRY
    };

    let cancel = AtomicBool::new(false);
    let error = download_with(&impatient, &model, &folder.0, &cancel, &mut |_, _| {}).unwrap_err();

    assert!(matches!(error, LlmError::Network(_)), "{error:?}");
    assert_eq!(server.requests(), [None]);
}

#[test]
fn a_file_of_another_size_is_refused_before_its_bytes_come() {
    let content = content();
    let server = Server::start(content, &[Answer::Total(SIZE + 1)]);
    let (folder, model) = (Folder::new(), model(server.url, content));

    let error = run(&folder, &model).unwrap_err();
    let LlmError::WrongSize { actual, expected } = error else {
        panic!("{error:?}");
    };
    assert_eq!((actual, expected), (SIZE as u64 + 1, SIZE as u64));

    // The part of an earlier download is not the server's fault.
    folder.put("model.gguf.part", &content[..1_000]);
    assert!(matches!(
        run(&folder, &model),
        Err(LlmError::WrongSize { .. })
    ));
    assert_eq!(fs::metadata(folder.part()).unwrap().len(), 1_000);
}

#[test]
fn a_file_with_a_wrong_hash_is_deleted() {
    let content = content();
    let server = Server::start(content, &[Answer::Good]);
    let folder = Folder::new();
    let model = ModelFile {
        sha256: hash_of(b"another file"),
        ..model(server.url, content)
    };

    let error = run(&folder, &model).unwrap_err();

    assert!(matches!(error, LlmError::WrongHash), "{error:?}");
    assert!(!is_installed(&folder.0, &model));
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 0);
}

#[test]
fn damaged_beginnings_are_noticed_and_replaced() {
    let content = content();
    let server = Server::start(content, &[Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));

    // Complete, too long, or an old version under the final name.
    for (name, length) in [
        ("model.gguf.part", SIZE),
        ("model.gguf.part", SIZE + 5),
        ("model.gguf", SIZE),
        ("model.gguf", 10),
    ] {
        remove(&folder.0, &model).unwrap();
        folder.put(name, &vec![7; length]);
        run(&folder, &model).unwrap();
        assert_installed(&folder, &model, content);
        assert_eq!(server.requests(), [None], "{name} {length}");
    }
}

#[test]
fn a_file_copied_by_hand_is_checked_and_not_downloaded() {
    let content = content();
    let server = Server::start(content, &[Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    folder.put("model.gguf", content);
    folder.put("model.gguf.part", &content[..1_000]);
    assert!(!is_installed(&folder.0, &model));

    run(&folder, &model).unwrap();

    assert_installed(&folder, &model, content);
    assert!(server.requests().is_empty());
}

#[test]
fn a_cancel_in_the_middle_keeps_the_part_and_the_next_call_goes_on() {
    let content = content();
    let server = Server::start(content, &[Answer::SilentAfter(1_000_000), Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    let cancel = AtomicBool::new(false);
    let done = AtomicU64::new(0);

    let (error, delay) = thread::scope(|scope| {
        let job = scope.spawn(|| {
            let result = download_with(&HURRY, &model, &folder.0, &cancel, &mut |bytes, _| {
                done.store(bytes, Ordering::Relaxed);
            });
            (result.unwrap_err(), Instant::now())
        });
        while done.load(Ordering::Relaxed) < 1_000_000 {
            thread::sleep(Duration::from_millis(5));
        }
        // The network is silent now, and nothing would wake the download for half a minute.
        let start = Instant::now();
        cancel.store(true, Ordering::Relaxed);
        let (error, end) = job.join().unwrap();
        (error, end - start)
    });

    assert!(matches!(error, LlmError::Cancelled), "{error:?}");
    assert!(delay < Duration::from_secs(1), "{delay:?}");
    assert_eq!(server.requests(), [None]);

    run(&folder, &model).unwrap();
    assert_installed(&folder, &model, content);
    assert_eq!(server.requests(), [range_from(1_000_000)]);
}

#[test]
fn nobody_listening_is_a_network_error_at_once() {
    let port = {
        let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        free.local_addr().unwrap().port()
    };
    let url = format!("http://127.0.0.1:{port}/model.gguf").leak();
    let folder = Folder::new();

    let start = Instant::now();
    let error = download(
        &model(url, b"abc"),
        &folder.0,
        &AtomicBool::new(false),
        &mut |_, _| {},
    )
    .unwrap_err();

    assert!(matches!(error, LlmError::Network(_)), "{error:?}");
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_missing_page_is_not_asked_for_twice() {
    let content = content();
    let server = Server::start(content, &[Answer::Status(404)]);
    let (folder, model) = (Folder::new(), model(server.url, content));

    let error = run(&folder, &model).unwrap_err();

    assert!(matches!(error, LlmError::Server(404)), "{error:?}");
    assert_eq!(server.requests().len(), 1);
}

#[test]
fn a_model_that_cannot_fit_is_refused_before_the_download() {
    let content = content();
    let server = Server::start(content, &[Answer::Good]);
    let folder = Folder::new();
    let model = ModelFile {
        bytes: u64::MAX / 4,
        ..model(server.url, content)
    };

    let error = run(&folder, &model).unwrap_err();

    assert!(matches!(error, LlmError::NoSpace { .. }), "{error:?}");
    assert!(server.requests().is_empty());
}

/// Somebody who frees what the message says must not hear a larger number then.
#[test]
fn a_disk_that_fills_up_needs_what_the_next_attempt_asks_for() {
    let folder = Folder::new();
    let model = ModelFile {
        bytes: u64::MAX / 4,
        ..model("http://127.0.0.1:1/", b"abc")
    };
    folder.put("model.gguf.part", &[7; 1_000]);
    let cancel = AtomicBool::new(false);
    let part = Part::open(&folder.0.join("model.gguf"), &model, &cancel).unwrap();
    let job = Job {
        part,
        model: &model,
        cancel: &cancel,
        on_progress: &mut |_, _| {},
        reported: (Instant::now(), 0),
    };
    let needed = |error| match error {
        LlmError::NoSpace { needed } => needed,
        other => panic!("{other:?}"),
    };
    let in_the_middle = needed(job.file(ErrorKind::StorageFull.into()));
    drop(job);
    let before_the_start = needed(run(&folder, &model).unwrap_err());
    assert_eq!(in_the_middle, before_the_start);
    assert_eq!(in_the_middle, model.bytes - 1_000 + SPARE_BYTES);
}

#[test]
fn two_downloads_of_one_model_do_not_mix() {
    let content = content();
    let server = Server::start(content, &[Answer::SilentAfter(1_000)]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    let cancel = AtomicBool::new(false);

    thread::scope(|scope| {
        let first =
            scope.spawn(|| download_with(&HURRY, &model, &folder.0, &cancel, &mut |_, _| {}));
        while fs::metadata(folder.part()).map_or(0, |file| file.len()) < 1_000 {
            thread::sleep(Duration::from_millis(5));
        }
        let error = run(&folder, &model).unwrap_err();
        assert!(matches!(error, LlmError::Busy), "{error:?}");
        cancel.store(true, Ordering::Relaxed);
        assert!(first.join().unwrap().is_err());
    });
}

/// The app may run twice, for example on a desktop.
#[test]
fn removing_spares_what_another_app_is_downloading() {
    let content = content();
    let server = Server::start(content, &[Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    let mut removals = 0;
    let result = download_with(
        &HURRY,
        &model,
        &folder.0,
        &AtomicBool::new(false),
        &mut |_, _| {
            remove(&folder.0, &model).unwrap();
            removals += 1;
        },
    );
    assert!(removals > 0);
    result.unwrap();
    assert_installed(&folder, &model, content);
}

/// The lock has to be there from the first moment of the file to its last.
#[test]
fn no_moment_is_bad_for_a_delete_by_another_app() {
    let content = &content()[..10_000];
    let server = Server::start(content, &[Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    let (deletes, is_over) = (AtomicU32::new(0), AtomicBool::new(false));
    let download = |_| {
        // One that began under the last download may end first: only with files
        // as small as this one would it still be there for the next.
        let before = deletes.load(Ordering::Relaxed);
        while deletes.load(Ordering::Relaxed) == before {
            thread::yield_now();
        }
        run(&folder, &model).err()
    };
    let errors: Vec<LlmError> = thread::scope(|scope| {
        scope.spawn(|| {
            while !is_over.load(Ordering::Relaxed) {
                remove(&folder.0, &model).unwrap();
                deletes.fetch_add(1, Ordering::Relaxed);
            }
        });
        // The other one also holds the lock for the moment in which it deletes.
        let errors = (0..300).filter_map(download);
        let errors = errors.filter(|it| !matches!(it, LlmError::Busy)).collect();
        is_over.store(true, Ordering::Relaxed);
        errors
    });
    assert!(errors.is_empty(), "{} errors: {errors:?}", errors.len());
}

#[test]
fn removing_leaves_nothing_behind() {
    let content = content();
    let server = Server::start(content, &[Answer::Good]);
    let (folder, model) = (Folder::new(), model(server.url, content));
    run(&folder, &model).unwrap();
    folder.put("model.gguf.part", b"rest");

    remove(&folder.0, &model).unwrap();
    remove(&folder.0, &model).unwrap();

    assert!(!is_installed(&folder.0, &model));
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 0);
}
