//! The platform's Back. The signals are global, so this is a program of its own.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use mail_app::{MailWindow, Shell, signals};
use std::path::PathBuf;

#[test]
fn back_closes_the_thread_and_then_belongs_to_the_system() {
    let shell = Shell {
        data_dir: PathBuf::new(),
        web_view: None,
        open_url: Box::new(|_| {}),
    };
    let mut harness = Harness::builder().build_eframe(|cc| MailWindow::new(cc, shell));
    harness.run();
    assert!(!signals::can_go_back());

    harness.get_by_label("Newsletter").click();
    harness.run();
    assert!(signals::can_go_back());

    // From another thread, as Android calls it.
    std::thread::spawn(signals::back)
        .join()
        .expect("the signal");
    assert!(harness.ctx.has_requested_repaint());
    harness.run();
    assert!(harness.query_by_label("Close").is_none());
    assert!(harness.query_by_label("Newsletter").is_some());
    assert!(!signals::can_go_back());
}
