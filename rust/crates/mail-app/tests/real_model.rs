//! The worker with a real model. Needs the file of one of the app's models and
//! is off by default:
//!
//!   MAIL_LLM_MODEL=/path/to/Qwen3.5-0.8B-Q4_K_M.gguf \
//!     cargo test -p mail-app --test real_model -- --ignored --nocapture

#![cfg(unix)]

use jiff::{Timestamp, tz::TimeZone};
use mail_app::worker::{self, ModelWorker};
use mail_app_core::{App, Effect, Event, Intent, Phase, Tab, demo_mailbox, models};
use mail_app_core::{SummaryItem, SummaryState};
use mail_kernel::chat::{ChatMessage, Role};
use mail_kernel::dates::{Clock, DateFormat};
use mail_kernel::model::ModelFile;
use mail_kernel::on_device::on_device_messages;
use mail_kernel::summary::clean_summary;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::{env, fs};

const PATIENCE: Duration = Duration::from_secs(300);

/// The folder of an app into which somebody has copied the model.
struct Folder {
    dir: PathBuf,
    /// One model at a time, or the tests would measure each other.
    _turn: MutexGuard<'static, ()>,
}

impl Folder {
    fn new() -> Folder {
        static TURN: Mutex<()> = Mutex::new(());
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = env::temp_dir().join(format!("mail-model-{}", std::process::id()));
        fs::create_dir_all(dir.join("models")).unwrap();
        // On a Mac the copy takes no space.
        fs::copy(file(), dir.join("models").join(model().file_name)).unwrap();
        Folder { dir, _turn: turn }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn file() -> PathBuf {
    let file = env::var_os("MAIL_LLM_MODEL");
    file.expect("MAIL_LLM_MODEL is the path of a GGUF file")
        .into()
}

/// The one that `MAIL_LLM_MODEL` names. It cannot be downloaded here.
fn model() -> ModelFile {
    let file = file();
    let name = file.file_name().unwrap();
    let mut all = models::ALL.into_iter();
    ModelFile {
        url: "http://127.0.0.1:1/",
        ..all
            .find(|it| it.file_name == name)
            .expect("a model of the app")
    }
}

fn start(dir: &Path) -> Box<dyn ModelWorker> {
    worker::start(dir, model(), &egui::Context::default())
}

fn summarize(job: u64, subject: &str, content: &str) -> Effect {
    let messages = on_device_messages(subject, content);
    Effect::Summarize { job, messages }
}

fn invoice(job: u64) -> Effect {
    let content = "Dzień dobry, w załączeniu faktura FT/0118 za hosting. Kwota do zapłaty: \
        123,00 zł brutto. Termin płatności: 14 dni.";
    summarize(job, "Faktura VAT nr FT/0118", content)
}

/// Keeps the model busy until it runs out of tokens, which takes seconds.
fn count_to_a_thousand(job: u64) -> Effect {
    let content = "Write the numbers from one to one thousand as English words, separated by \
        commas. Do not leave out any of them."
        .to_owned();
    let role = Role::User;
    let messages = vec![ChatMessage { role, content }];
    Effect::Summarize { job, messages }
}

/// All events up to the answer to this job.
fn events_until(worker: &mut dyn ModelWorker, job: u64) -> Vec<Event> {
    let start = Instant::now();
    let mut events = Vec::new();
    let is_answer = |it: &Event| matches!(it, Event::SummaryFinished { job: it, .. } if *it == job);
    while !events.iter().any(is_answer) {
        assert!(start.elapsed() < PATIENCE, "only {events:?}");
        sleep(Duration::from_millis(5));
        events.extend(worker.take_events());
    }
    events
}

fn summary_in(events: &[Event]) -> String {
    match events {
        [.., Event::SummaryFinished { result, .. }] => clean_summary(result.as_ref().unwrap()),
        other => panic!("{other:?}"),
    }
    .expect("some text")
}

#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn a_copied_model_is_checked_loaded_and_writes() {
    let folder = Folder::new();
    let mut worker = start(&folder.dir);
    worker.run(Effect::CheckModel);
    // Finds the whole file, so that only its hash is left to check.
    worker.run(Effect::DownloadModel);
    worker.run(Effect::CheckModel);
    worker.run(invoice(1));

    let mut events = events_until(&mut *worker, 1);
    let summary = summary_in(&events);
    println!("{summary}");
    assert!(summary.contains("FT/0118"));
    events.pop();
    events.retain(|it| !matches!(it, Event::DownloadProgress { .. }));
    let checked = |installed| Event::ModelChecked { installed };
    let expected = [
        checked(false),
        Event::DownloadFinished(Ok(())),
        checked(true),
    ];
    assert_eq!(events, expected);
}

#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn a_stopped_summary_makes_room_for_the_next() {
    let folder = Folder::new();
    let mut worker = start(&folder.dir);
    worker.run(invoice(1));
    events_until(&mut *worker, 1);

    for (job, wait) in [(2, 0), (4, 50), (6, 300), (8, 1000)] {
        worker.run(count_to_a_thousand(job));
        sleep(Duration::from_millis(wait));
        let start = Instant::now();
        worker.run(Effect::StopSummary { job });
        worker.run(invoice(job + 1));
        let events = events_until(&mut *worker, job + 1);
        println!(
            "stopped after {wait} ms, the next one took {:?}",
            start.elapsed()
        );
        assert_eq!(events.len(), 1, "{events:?}");
        assert!(summary_in(&events).contains("FT/0118"));
    }
}

#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn releasing_frees_the_memory_and_deleting_the_disk() {
    let folder = Folder::new();
    let mut worker = start(&folder.dir);
    worker.run(invoice(1));
    events_until(&mut *worker, 1);
    let loaded = resident_megabytes();

    // Nobody has checked the copied file, so it does not count as installed.
    let wait_for_check = |worker: &mut dyn ModelWorker| {
        let start = Instant::now();
        let mut events = Vec::new();
        while events.is_empty() {
            assert!(start.elapsed() < PATIENCE);
            sleep(Duration::from_millis(5));
            events = worker.take_events();
        }
        assert_eq!(events, [Event::ModelChecked { installed: false }]);
    };
    worker.run(Effect::ReleaseModel);
    worker.run(Effect::CheckModel);
    wait_for_check(&mut *worker);
    let released = resident_megabytes();
    println!("{loaded} MB in memory with the model, {released} MB without it");
    assert!(loaded - released > (model().bytes / 2_000_000) as i64);

    worker.run(Effect::DeleteModel);
    wait_for_check(&mut *worker);
    let left = fs::read_dir(folder.dir.join("models")).unwrap();
    assert_eq!(left.count(), 0);
    worker.run(invoice(2));
    let events = events_until(&mut *worker, 2);
    println!("{events:?}");
    assert!(matches!(
        &events[..],
        [
            Event::ModelChecked { installed: false },
            Event::SummaryFinished { result: Err(_), .. }
        ]
    ));
}

/// On a phone in the background nobody releases it.
#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn a_model_without_work_leaves_the_memory_and_comes_back_for_the_next_job() {
    let folder = Folder::new();
    let mut worker = start(&folder.dir);
    worker.run(invoice(1));
    events_until(&mut *worker, 1);

    let start = Instant::now();
    let loaded = resident_megabytes();
    while loaded - resident_megabytes() < (model().bytes / 2_000_000) as i64 {
        assert!(start.elapsed() < PATIENCE);
        sleep(Duration::from_millis(100));
    }
    let freed = resident_megabytes();
    println!(
        "{loaded} MB, {freed} MB after {:.1?} without work",
        start.elapsed()
    );
    worker.run(invoice(2));
    assert!(summary_in(&events_until(&mut *worker, 2)).contains("FT/0118"));
}

/// With the pages of the file that are mapped.
fn resident_megabytes() -> i64 {
    let mut ps = Command::new("ps");
    ps.args(["-o", "rss=", "-p", &std::process::id().to_string()]);
    let kilobytes = String::from_utf8(ps.output().unwrap().stdout).unwrap();
    kilobytes.trim().parse::<i64>().unwrap() / 1000
}

/// The most that this program has taken so far. The pages of the model file
/// count only as resident: the system can take them back at any time.
fn peak_memory() -> String {
    // SAFETY: zero is a valid value of every field, and the calls fill them in.
    unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &raw mut usage);
        #[cfg(target_os = "macos")]
        {
            let mut info: libc::rusage_info_v4 = std::mem::zeroed();
            let flavor = libc::RUSAGE_INFO_V4;
            libc::proc_pid_rusage(libc::getpid(), flavor, (&raw mut info).cast());
            format!(
                "at most {} MB resident, {} MB of them its own",
                usage.ru_maxrss / 1_000_000,
                info.ri_lifetime_max_phys_footprint / 1_000_000
            )
        }
        #[cfg(not(target_os = "macos"))]
        format!("at most {} MB resident", usage.ru_maxrss / 1000)
    }
}

/// Tells the test that it is the program that quits, and when: "write 20" is
/// 20 ms after a summary was begun, "load 20" the same with the model still
/// to be loaded.
const QUIT: &str = "MAIL_MODEL_QUIT";
const FOLDER: &str = "MAIL_MODEL_FOLDER";

/// llama.cpp crashes when its exit handlers run under a model that is at work.
/// That can only be seen from outside, so the test starts itself again.
#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn a_program_may_quit_while_the_model_writes_or_loads() {
    if let Ok(when) = env::var(QUIT) {
        quit(&when);
    }
    let folder = Folder::new();
    let writing = (0..50).map(|run| format!("write {}", 7 * run));
    let loading = (0..20).map(|run| format!("load {}", 50 * run));
    let mut crashes = Vec::new();
    for when in writing.chain(loading) {
        let Output { status, stdout, .. } = Command::new(env::current_exe().unwrap())
            .args(["--ignored", "--exact", "--nocapture"])
            .arg("a_program_may_quit_while_the_model_writes_or_loads")
            .env(QUIT, &when)
            .env(FOLDER, &folder.dir)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&stdout);
        let dropped = said.lines().find(|it| it.starts_with("dropped"));
        println!("{when} ms: {}, {status}", dropped.expect("the end"));
        if status.signal().is_some() {
            crashes.push(when);
        }
    }
    assert!(crashes.is_empty(), "{} crashes: {crashes:?}", crashes.len());
}

fn quit(when: &str) -> ! {
    let (phase, wait) = when.split_once(' ').unwrap();
    let mut worker = start(Path::new(&env::var_os(FOLDER).unwrap()));
    if phase == "write" {
        worker.run(invoice(1));
        events_until(&mut *worker, 1);
    }
    worker.run(count_to_a_thousand(2));
    sleep(Duration::from_millis(wait.parse().unwrap()));
    assert_eq!(worker.take_events(), [], "the model is still at work");
    let start = Instant::now();
    drop(worker);
    println!("dropped in {:?}", start.elapsed());
    std::process::exit(0)
}

#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn the_window_never_waits_for_the_model() {
    let folder = Folder::new();
    let mut worker = start(&folder.dir);
    // It tells how much of the time is up to the machine.
    let mut idle = start(&folder.dir);
    let [mut runs, mut takes, mut idle_takes] = [const { Vec::new() }; 3];

    fn time<T>(times: &mut Vec<Duration>, call: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let result = call();
        times.push(start.elapsed());
        result
    }
    // Draws frames until something has happened, but not for longer than this.
    let mut draw = |effects: Vec<Effect>, longest: Duration| {
        let start = Instant::now();
        for effect in effects {
            time(&mut runs, || worker.run(effect));
        }
        while start.elapsed() < longest {
            sleep(Duration::from_millis(8));
            let events = time(&mut takes, || worker.take_events());
            time(&mut idle_takes, || idle.take_events());
            if !events.is_empty() {
                return true;
            }
        }
        false
    };
    for run in 0..10 {
        let [job, next] = [2 * run + 1, 2 * run + 2];
        // About half of it is for loading.
        let has_answered = draw(vec![count_to_a_thousand(job)], Duration::from_secs(1));
        assert!(!has_answered, "it still writes");
        let stopped = Effect::StopSummary { job };
        assert!(draw(vec![stopped, invoice(next)], PATIENCE));
        draw(vec![Effect::ReleaseModel], Duration::ZERO);
    }

    for (name, mut times) in [
        ("run", runs),
        ("take_events", takes),
        ("take_events with nothing to do", idle_takes),
    ] {
        times.sort();
        let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize];
        let slow = times.iter().filter(|it| it.as_micros() >= 1000).count();
        println!(
            "{name}: {} calls, half below {:?}, 99 % below {:?}, the longest {:?}, {slow} above 1 ms",
            times.len(),
            at(0.5),
            at(0.99),
            at(1.0)
        );
        assert!(at(0.99) < Duration::from_millis(1), "{name}");
    }
}

/// The whole app but for the window, from the first start to the last summary.
#[test]
#[ignore = "needs MAIL_LLM_MODEL"]
fn the_unread_mail_of_the_demo_is_summarized() {
    let folder = Folder::new();
    let clock = Clock {
        now: Timestamp::now(),
        zone: TimeZone::system(),
        format: DateFormat::Pl,
    };
    let start = Instant::now();
    let mut worker = self::start(&folder.dir);
    let (mut app, mut effects) = App::new(demo_mailbox(&clock), model(), &clock);
    effects.extend(app.handle(Intent::SelectTab(Tab::Summary), &clock));
    let mut banners = Vec::new();
    let mut last = None;
    let mut times = Vec::new();
    let mut begun = start;
    while app.summaries().phase() != Phase::Done {
        assert!(start.elapsed() < PATIENCE, "{:?}", app.summaries().phase());
        for effect in effects.drain(..) {
            if matches!(effect, Effect::Summarize { .. }) {
                begun = Instant::now();
            }
            last = Some(effect.clone());
            worker.run(effect);
        }
        sleep(Duration::from_millis(8));
        for event in worker.take_events() {
            if matches!(event, Event::SummaryFinished { .. }) {
                times.push(begun.elapsed());
            }
            effects.extend(app.receive(event, &clock));
        }
        // The copied file was never checked, so the card offers the download.
        if app.model().can_download() {
            effects.extend(app.handle(Intent::DownloadModel, &clock));
        }
        let banner = app.summaries().banner().map(str::to_owned);
        if banners.last() != banner.as_ref() {
            banners.extend(banner);
        }
    }
    println!("{banners:#?}\ndone after {:?}\n", start.elapsed());
    assert!(matches!(last, Some(Effect::Summarize { .. })));
    assert_eq!(effects, [Effect::ReleaseModel]);

    let items = app.summaries().items();
    for (item, time) in items.iter().zip(&times) {
        let SummaryItem {
            sender, subject, ..
        } = item;
        println!("{sender} | {subject} | {time:.1?}\n{:?}\n", item.state);
    }
    println!("{}", peak_memory());
    assert_eq!(times.len(), items.len());
    assert_eq!(items.len(), 9);
    assert!(items.iter().all(|it| it.state != SummaryState::Loading));
    // LFM3 thinks now and then until its tokens run out, and that is an error.
    let is_ready = |it: &&SummaryItem| matches!(it.state, SummaryState::Ready(_));
    assert!(items.iter().filter(is_ready).count() > items.len() / 2);
}
