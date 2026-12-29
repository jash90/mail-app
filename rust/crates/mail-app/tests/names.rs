//! What a screen reader finds: a role and a name for everything to press, and
//! headings to jump along. The harness itself fails on a control without a name.

mod support;

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use mail_app_core::{Effect, Event};
use support::*;

/// The controls, headings and mails of the window, in the order they are read.
fn read(window: &Window) -> Vec<String> {
    let nodes = window.query_all_by(|node| {
        let read = [
            Role::Button,
            Role::Tab,
            Role::Heading,
            Role::Dialog,
            Role::Document,
        ];
        read.contains(&node.role())
    });
    let texts = nodes.map(|node| {
        let node = node.accesskit_node();
        let mut text = format!("{:?} {}", node.role(), name(&node));
        if let Some(level) = node.level() {
            text = format!("H{level} {}", name(&node));
        }
        if node.is_selected() == Some(true) {
            text.push_str(" (selected)");
        }
        if node.is_disabled() {
            text.push_str(" (disabled)");
        }
        text
    });
    texts.collect()
}

#[test]
fn the_inbox() {
    let (window, _) = setup(PHONE).open();
    assert_eq!(
        read(&window)[..6],
        [
            "Tab Inbox (selected)",
            "Tab Summary",
            "H1 Inbox",
            "H2 All mail 33",
            "H3 Today",
            "Button Katarzyna Zielińska, Spotkanie zespołu przeniesione na czwartek 14:00, 08:18",
        ]
    );
}

#[test]
fn a_thread() {
    let (mut window, _) = setup(PHONE).open();
    open(&mut window, "Zdjęcia z Mazur");
    let expected = ["H1 Zdjęcia z Mazur 📸", "Button Close", "Document Messages"];
    assert_eq!(read(&window), expected);
}

#[test]
fn the_summary_tab() {
    let (mut window, outside) = setup(PHONE).open();
    outside.report(Event::ModelChecked { installed: false });
    window.run();
    select_tab(&mut window, "Summary");
    window.run();
    let card = "Button Qwen 3.5 2B (Alibaba), 1.3 GB";
    assert_eq!(
        read(&window),
        [
            "Tab Inbox",
            "Tab Summary (selected)",
            "H1 AI Summary",
            &format!("{card}, Pobierz"),
        ]
    );

    window.get_by_label_contains("Pobierz").click();
    window.run();
    let names = read(&window);
    let expected = [&format!("{card}, 0% (disabled)"), "Button Anuluj"];
    assert_eq!(names[3..], expected);
    let bar = window.get_by_role(Role::ProgressIndicator);
    assert_eq!(bar.accesskit_node().numeric_value(), Some(0.0));
}

#[test]
fn the_question_is_a_dialog_with_a_name() {
    let (mut window, outside) = setup(PHONE)
        .with_mailbox(mail_app_core::Mailbox::default())
        .open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    select_tab(&mut window, "Summary");
    window.run();
    // A screen reader asks for the menu of the card
    window.get_by_label_contains("● Aktywny").click_accesskit();
    window.run();
    assert!(window.query_by_role(Role::Dialog).is_none());
    let card = window.get_by_label_contains("● Aktywny");
    let node = card.accesskit_node();
    let supports_menu = node
        .data()
        .supports_action(egui::accesskit::Action::ShowContextMenu);
    assert!(supports_menu);
    let (target_node, target_tree) = node.locate();
    window.event(egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::ShowContextMenu,
            target_node,
            target_tree,
            data: None,
        },
    ));
    window.run();
    window.get_by_role_and_label(Role::Dialog, "Usuń model");
    window
        .get_by_role_and_label(Role::Button, "Usuń")
        .click_accesskit();
    window.run();
    assert_eq!(outside.take_effects(), [Effect::DeleteModel]);
}
