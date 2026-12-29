//! The platform's Back. The signals are global, so this is a program of its own,
//! and a single test.

mod support;

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable as _;
use mail_app::signals;
use mail_app_core::Event;
use support::*;

/// From another thread, as Android calls it.
fn back(window: &mut Window) {
    std::thread::spawn(signals::back)
        .join()
        .expect("the signal");
    assert!(window.ctx.has_requested_repaint());
    window.run();
}

#[test]
fn back_closes_what_is_on_top_and_then_belongs_to_the_system() {
    let (mut window, outside) = setup(PHONE).with_mailbox(read_mailbox()).open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    assert!(!signals::can_go_back());

    // The thread
    open(&mut window, "Code review");
    assert!(signals::can_go_back());
    back(&mut window);
    assert!(window.query_by_label("Close").is_none());
    line(&window, "Code review");
    assert!(!signals::can_go_back());

    // The question, then the Summary tab
    select_tab(&mut window, "Summary");
    window.run();
    assert!(signals::can_go_back());
    window.get_by_label_contains("● Aktywny").click_secondary();
    window.run();
    window.get_by_role_and_label(Role::Dialog, "Usuń model");
    back(&mut window);
    assert!(window.query_by_role(Role::Dialog).is_none());
    window.get_by_role_and_label(Role::Heading, "AI Summary");
    back(&mut window);
    window.get_by_role_and_label(Role::Heading, "Inbox");
    assert!(!signals::can_go_back());

    // On a phone a thread is on top of the Summary tab as well
    window.set_size(DESKTOP.into());
    window.run();
    open(&mut window, "Code review");
    select_tab(&mut window, "Summary");
    window.set_size(PHONE.into());
    window.run();
    window.get_by_label("Close");
    back(&mut window);
    window.get_by_role_and_label(Role::Heading, "AI Summary");
    back(&mut window);
    assert!(!signals::can_go_back());
}

fn read_mailbox() -> mail_app_core::Mailbox {
    let mut mailbox = mail_app_core::demo_mailbox(&clock());
    for thread in &mut mailbox.threads {
        thread.is_read = true;
    }
    mailbox
}
