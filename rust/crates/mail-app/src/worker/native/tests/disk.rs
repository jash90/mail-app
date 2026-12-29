//! What the app hears about the file of the model, above all when it is not as
//! the app believes.

use super::*;
use mail_app_core::{App, Intent, ModelState, Phase, SummaryState, Tab, demo_mailbox};
use mail_kernel::dates::{Clock, DateFormat};

/// Its model needs a file.
fn start_with_file(folder: &Folder, server: &Server, diary: &Diary) -> NativeWorker {
    let (ctx, load) = (egui::Context::default(), diary.clone().load_file());
    NativeWorker::with_engine(&folder.0, model(server.url), &ctx, load, REST)
}

/// As a second copy of the app does it.
fn delete_behind_the_back(folder: &Folder) {
    let mut other = start_offline(folder, &Diary::default());
    other.run(Effect::DeleteModel);
    assert_eq!(answers(&mut other), ["missing"]);
}

/// Nothing can be deleted from the folder of the models as long as this lives.
#[cfg(unix)]
struct Protected(PathBuf);

#[cfg(unix)]
impl Protected {
    /// `None`: this user may do everything.
    fn new(folder: &Folder) -> Option<Protected> {
        // SAFETY: it only returns a number.
        let is_root = unsafe { libc::geteuid() } == 0;
        let protected = Protected(folder.0.join("models"));
        protected.set_mode(0o555);
        (!is_root).then_some(protected)
    }

    fn set_mode(&self, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        let permissions = fs::Permissions::from_mode(mode);
        fs::set_permissions(&self.0, permissions).unwrap();
    }
}

#[cfg(unix)]
impl Drop for Protected {
    fn drop(&mut self) {
        self.set_mode(0o755);
    }
}

#[test]
fn a_job_without_a_model_tells_that_it_is_gone_and_then_fails() {
    let server = Server::start(content(), &[Answer::Good]);
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start_with_file(&folder, &server, &diary);
    worker.run(Effect::DownloadModel);
    worker.run(summarize(1, "Faktura"));
    assert_eq!(answers(&mut worker), ["downloaded", "summary 1"]);

    // What is in memory can go on.
    delete_behind_the_back(&folder);
    worker.run(summarize(2, "Faktura"));
    assert_eq!(answers(&mut worker), ["summary 2"]);

    worker.run(Effect::ReleaseModel);
    worker.run(summarize(3, "Faktura"));
    let why = "no summary 3: Nie udało się wczytać modelu: no file";
    assert_eq!(answers(&mut worker), ["missing", why]);
}

/// With mail-llm's own engine.
#[test]
fn a_file_that_cannot_be_loaded_is_still_there() {
    let server = Server::start(content(), &[Answer::Good]);
    let folder = Folder::new();
    let mut worker = NativeWorker::new(&folder.0, model(server.url), &egui::Context::default());
    let why = "no summary 1: Nie udało się wczytać modelu: ";

    worker.run(summarize(1, "Faktura"));
    let without_a_file = answers(&mut worker);
    assert_eq!(without_a_file.len(), 2, "{without_a_file:?}");
    assert_eq!(without_a_file[0], "missing");
    assert!(without_a_file[1].starts_with(why), "{without_a_file:?}");

    worker.run(Effect::DownloadModel);
    worker.run(summarize(1, "Faktura"));
    let with_garbage = answers(&mut worker);
    assert_eq!(with_garbage.len(), 2, "{with_garbage:?}");
    assert_eq!(with_garbage[0], "downloaded");
    assert!(with_garbage[1].starts_with(why), "{with_garbage:?}");
}

#[cfg(unix)]
#[test]
fn a_delete_that_fails_is_no_secret() {
    let server = Server::start(content(), &[Answer::Good]);
    let folder = Folder::new();
    let mut worker = start_with_file(&folder, &server, &Diary::default());
    worker.run(Effect::DownloadModel);
    assert_eq!(answers(&mut worker), ["downloaded"]);
    let Some(protected) = Protected::new(&folder) else {
        return;
    };
    worker.run(Effect::DeleteModel);
    assert_eq!(answers(&mut worker), ["there"]);

    // The user was fast, and the file is there whatever he wanted then.
    worker.run(summarize(1, "for ever"));
    worker.run(Effect::DeleteModel);
    worker.run(Effect::DownloadModel);
    worker.run(Effect::CancelDownload);
    worker.run(Effect::StopSummary { job: 1 });
    assert_eq!(answers(&mut worker), ["there", "downloaded"]);

    drop(protected);
    worker.run(Effect::DeleteModel);
    assert_eq!(answers(&mut worker), ["missing"]);
    assert_eq!(folder.models(), 0);
}

/// The app with this worker, without a window.
struct Together {
    app: App,
    worker: NativeWorker,
    clock: Clock,
}

impl Together {
    fn start(folder: &Folder, server: &Server) -> Together {
        let clock = Clock {
            now: "2026-12-28T07:20:00Z".parse().unwrap(),
            zone: jiff::tz::TimeZone::UTC,
            format: DateFormat::Pl,
        };
        let worker = start_with_file(folder, server, &Diary::default());
        let (app, effects) = App::new(demo_mailbox(&clock), model(server.url), &clock);
        let mut together = Together { app, worker, clock };
        together.run(effects);
        together.until(|app| *app.model().state() != ModelState::Checking);
        together
    }

    fn run(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            self.worker.run(effect);
        }
    }

    fn want(&mut self, intent: Intent) {
        let effects = self.app.handle(intent, &self.clock);
        self.run(effects);
    }

    fn until(&mut self, is_reached: impl Fn(&App) -> bool) {
        let start = Instant::now();
        while !is_reached(&self.app) {
            let state = self.app.model().state();
            assert!(start.elapsed() < PATIENCE, "{state:?}");
            thread::sleep(Duration::from_millis(2));
            for event in self.worker.take_events() {
                let effects = self.app.receive(event, &self.clock);
                self.run(effects);
            }
        }
    }
}

fn is_installed(app: &App) -> bool {
    *app.model().state() == ModelState::Installed
}

fn is_missing(app: &App) -> bool {
    *app.model().state() == ModelState::Missing
}

#[test]
fn the_card_offers_a_model_that_somebody_else_has_deleted() {
    let server = Server::start(content(), &[Answer::Good]);
    let folder = Folder::new();
    let mut together = Together::start(&folder, &server);
    together.want(Intent::DownloadModel);
    together.until(is_installed);

    delete_behind_the_back(&folder);
    together.want(Intent::SelectTab(Tab::Summary));
    together.until(is_missing);
    assert!(together.app.model().can_download());
    assert!(together.app.summaries().items().is_empty());

    together.want(Intent::DownloadModel);
    together.until(|app| app.summaries().phase() == Phase::Done);
    let items = together.app.summaries().items();
    assert_eq!(items.len(), 9);
    let is_ready = |it: &SummaryState| matches!(it, SummaryState::Ready(_));
    assert!(items.iter().all(|it| is_ready(&it.state)), "{items:?}");
    assert_eq!(server.requests(), [None, None]);
}

#[cfg(unix)]
#[test]
fn the_card_keeps_a_model_that_cannot_be_deleted() {
    let server = Server::start(content(), &[Answer::Good]);
    let folder = Folder::new();
    let mut together = Together::start(&folder, &server);
    together.want(Intent::DownloadModel);
    together.until(is_installed);
    let Some(protected) = Protected::new(&folder) else {
        return;
    };
    together.want(Intent::DeleteModel);
    assert!(is_missing(&together.app));
    together.until(is_installed);

    drop(protected);
    together.want(Intent::DeleteModel);
    assert_eq!(answers(&mut together.worker), ["missing"]);
    assert_eq!(folder.models(), 0);
}
