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
