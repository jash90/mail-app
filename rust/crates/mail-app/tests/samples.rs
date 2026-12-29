//! The mail that the checks on the platforms look for.
#![cfg(feature = "samples")]

mod support;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use mail_app::MailWindow;
use support::*;

#[test]
fn hostile_and_plain_mail_stand_on_top_of_the_demo_list() {
    let outside = Outside::default();
    let shell = outside.shell();
    // The real clock: the samples belong to the start of the app
    let mut window = Harness::builder()
        .with_size(PHONE)
        .with_max_steps(10)
        .build_eframe(|cc| MailWindow::new(cc, shell));
    window.run();
    window.get_by_label("All mail 35");
    let rows = list(&window);
    assert!(rows[1].contains(", Plain text, "), "{rows:?}");
    assert!(rows[2].contains(", Hostile, "), "{rows:?}");

    open(&mut window, ", Hostile, ");
    let page = outside.take_pages().concat();
    assert!(page.contains("this line and the red border stay inside"));
    assert!(!page.contains("<script"));
    press(&mut window, "Close");

    open(&mut window, ", Plain text, ");
    let page = outside.take_pages().concat();
    assert!(page.contains("<pre>Cześć,"));
    assert!(page.contains("1 &lt; 2 &amp; 3 &gt; 2, a &lt;b&gt;to nie jest pogrubione"));
}
