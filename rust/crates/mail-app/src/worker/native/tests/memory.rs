//! How long the model stays in memory.

use super::*;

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
fn the_model_is_freed_before_its_file_is_deleted() {
    let server = Server::start(content(), &[Answer::Good]);
    let (folder, diary) = (Folder::new(), Diary::default());
    let mut worker = start(&folder, model(server.url), &diary);

    worker.run(Effect::DownloadModel);
    worker.run(summarize(1, "Faktura"));
    worker.run(Effect::DeleteModel);
    assert_eq!(answers(&mut worker), ["downloaded", "summary 1", "missing"]);
    assert_eq!(diary.entries(), [LOAD, "write 12", "free"]);
    assert_eq!(folder.models(), 0);
}

/// A phone in the background draws no frames, so nobody releases the model there.
#[test]
fn a_model_without_a_job_is_freed_after_a_while_and_comes_back_for_the_next() {
    const WHILE: Duration = Duration::from_millis(600);
    let (folder, diary) = (Folder::new(), Diary::default());
    let (ctx, load) = (egui::Context::default(), diary.clone().load());
    let mut worker = NativeWorker::with_engine(&folder.0, model(NO_SERVER), &ctx, load, WHILE);

    let mut last_job = Instant::now();
    for job in 1..=2 {
        last_job = Instant::now();
        worker.run(summarize(job, "Faktura"));
        thread::sleep(WHILE / 2);
    }
    // What does not need the model does not keep it.
    let is_freed = |entries: &[String]| {
        let last_job = entries.iter().position(|it| it == "write 13");
        last_job.is_some_and(|at| entries[at..].contains(&"free".to_owned()))
    };
    while !is_freed(&diary.entries()) {
        assert!(last_job.elapsed() < PATIENCE, "{:?}", diary.entries());
        worker.run(Effect::CheckModel);
        thread::sleep(Duration::from_millis(20));
    }
    assert!(last_job.elapsed() >= WHILE, "it has to wait");

    worker.run(summarize(3, "Faktura"));
    let answers = answers(&mut worker);
    assert!(answers.contains(&"summary 3".to_owned()), "{answers:?}");
    let entries = diary.entries();
    let end = entries.iter().position(|it| it == "write 14").unwrap();
    assert_eq!(entries[end - 2..end], ["free", LOAD]);
}
