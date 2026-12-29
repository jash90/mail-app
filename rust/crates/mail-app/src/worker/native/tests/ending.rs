//! What dropping the worker leaves behind.

use super::*;
use std::process::{Command, Stdio};

#[test]
fn dropping_the_worker_ends_its_download() {
    let server = Server::start(content(), &[Answer::SilentAfter(400_000), Answer::Good]);
    let folder = Folder::new();
    let mut worker = start(&folder, model(server.url), &Diary::default());
    worker.run(Effect::DownloadModel);
    events_until(&mut worker, |it| *it == progress(400_000));

    // The server says nothing more, and a download waits half a minute for it.
    end(worker);

    // Two downloads at a time would not be allowed.
    let mut worker = start(&folder, model(server.url), &Diary::default());
    worker.run(Effect::DownloadModel);
    assert_eq!(answers(&mut worker), ["downloaded"]);
    assert_eq!(server.requests(), [None, range_from(400_000)]);
}

#[test]
fn dropping_the_worker_calls_off_what_waits_but_still_deletes() {
    let server = Server::start(content(), &[Answer::Good]);
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start(&folder, model(server.url), &diary);
    worker.run(Effect::DownloadModel);
    assert_eq!(answers(&mut worker), ["downloaded"]);
    assert_eq!(server.requests(), [None]);

    worker.run(summarize(1, "for ever"));
    diary.wait_for("write 12");
    // The user has confirmed it and then closed the window.
    worker.run(Effect::DeleteModel);
    worker.run(Effect::DownloadModel);
    worker.run(summarize(2, "Faktura"));
    end(worker);

    assert_eq!(diary.entries(), [LOAD, "write 12", "stop", "free"]);
    assert_eq!(server.requests(), []);
    assert_eq!(folder.models(), 0);
}

/// Stands for those of llama.cpp, which free the GPU. A model that is still at
/// work crashes then.
extern "C" fn exit_handler() {
    // SAFETY: the process ends here.
    unsafe { libc::_exit(3) }
}

/// Like the first start on a Mac, when nothing can cut short what the thread
/// does. Only a program that ends shows it, so the test starts itself again.
#[test]
fn a_program_does_not_wait_for_a_thread_that_does_not_listen() {
    const WAKE: &str = "MAIL_WORKER_WAKE";
    if let Ok(wake) = std::env::var(WAKE) {
        // SAFETY: the handler touches nothing.
        unsafe { libc::atexit(exit_handler) };
        let (folder, diary) = (Folder::new(), Diary::default());
        let mut worker = start_offline(&folder, &diary);
        worker.run(summarize(1, "deaf"));
        diary.wait_for("write 12");
        drop(worker);
        if wake == "yes" {
            diary.add("wake up");
            diary.wait_for("free");
            thread::sleep(Duration::from_secs(1));
        }
        // Like the return from `main`. `std::process::exit` runs no handlers on
        // Windows.
        // SAFETY: no other thread ends the program at the same time.
        unsafe { libc::exit(0) }
    }
    // One that has come to its end in the meantime changes nothing.
    for (wake, code) in [("no", 1), ("yes", 3)] {
        let start = Instant::now();
        let status = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("worker::native::tests::ending::a_program_does_not_wait_for_a_thread_that_does_not_listen")
            .env(WAKE, wake)
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(code), "{wake}");
        assert!(start.elapsed() < PATIENCE / 2);
    }
}
