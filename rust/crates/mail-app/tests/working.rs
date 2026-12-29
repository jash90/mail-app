//! Whether the user waits for the model, which a phone has to know. The signals
//! are global, so this is a program of its own, and a single test.

mod support;

use egui_kittest::kittest::Queryable as _;
use mail_app::signals;
use mail_app_core::{Effect, Event};
use support::*;

#[test]
fn the_platform_knows_how_long_the_user_waits_for_the_model() {
    let (mut window, outside) = setup(PHONE).open();
    assert!(!signals::is_working(), "looking for the file takes no time");
    outside.report(Event::ModelChecked { installed: false });
    select_tab(&mut window, "Summary");
    assert!(!signals::is_working());

    // A download that the user stops, and one that fails
    for end in [
        Event::DownloadCancelled,
        Event::DownloadFinished(Err("Brak połączenia z serwerem.".into())),
    ] {
        window.get_by_label_contains("Pobierz").click();
        window.run();
        assert!(signals::is_working());
        #[cfg(target_os = "macos")]
        assert!(keeps_the_mac_awake());
        outside.report(end);
        window.run();
        assert!(!signals::is_working());
        #[cfg(target_os = "macos")]
        assert!(!keeps_the_mac_awake());
    }

    // One that ends well leads to the summaries. They count in the other tab too
    window.get_by_label_contains("Pobierz").click();
    window.run();
    outside.take_effects();
    outside.report(Event::DownloadFinished(Ok(())));
    window.run_steps(4);
    select_tab(&mut window, "Inbox");
    let mut answers = 0;
    while let [Effect::Summarize { job, .. }] = outside.take_effects()[..] {
        assert!(signals::is_working(), "after {answers} answers");
        let result = Ok("Spotkanie jest w czwartek.".into());
        outside.report(Event::SummaryFinished { job, result });
        window.run_steps(3);
        answers += 1;
    }
    assert_eq!(answers, 9);
    assert!(!signals::is_working());
}

/// Without this App Nap stops the work of a window that is covered.
#[cfg(target_os = "macos")]
fn keeps_the_mac_awake() -> bool {
    let mut pmset = std::process::Command::new("pmset");
    let output = pmset.args(["-g", "assertions"]).output().unwrap();
    let own = format!("pid {}(", std::process::id());
    String::from_utf8_lossy(&output.stdout).contains(&own)
}
