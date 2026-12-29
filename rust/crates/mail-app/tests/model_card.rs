//! The card of the language model, from the download to its deletion.

mod support;

use egui::Color32;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use mail_app_core::{Effect, Event, models};
use support::*;

const HINT: &str = "Dotknij aby pobrać i aktywować. Przytrzymaj aby usunąć.";
const QUESTION: &str = "Usunąć \"Qwen 3.5 2B (Alibaba)\"? Można go pobrać ponownie.";

/// The Summary tab, where the card is.
fn model_tab(is_installed: bool) -> (Window, Outside) {
    let (mut window, outside) = setup(PHONE)
        .with_mailbox(mail_app_core::Mailbox::default())
        .open();
    outside.report(Event::ModelChecked {
        installed: is_installed,
    });
    window.run();
    select_tab(&mut window, "Summary");
    window.run();
    (window, outside)
}

fn card(window: &Window) -> egui_kittest::Node<'_> {
    window.get_by_label_contains("Qwen 3.5 2B (Alibaba), 1.3 GB")
}

fn card_name(window: &Window) -> String {
    name(&card(window).accesskit_node())
}

fn color_of(window: &Window, text: &str) -> Color32 {
    let texts = painted(window);
    texts.iter().find(|it| it.text == text).expect(text).color
}

#[test]
fn without_a_model_the_tab_offers_one() {
    let (window, _) = model_tab(false);
    window.get_by_label(HINT);
    assert_eq!(card_name(&window), "Qwen 3.5 2B (Alibaba), 1.3 GB, Pobierz");
    assert_eq!(card(&window).accesskit_node().role(), Role::Button);
    let zinc_500 = Color32::from_rgb(0x71, 0x71, 0x7b);
    assert_eq!(color_of(&window, "Pobierz"), zinc_500);
    assert_eq!(color_of(&window, "Qwen 3.5 2B (Alibaba)"), Color32::WHITE);
    assert!(window.query_by_label("Refresh").is_none());
    assert!(window.query_by_label("Anuluj").is_none());
}

#[test]
fn a_tap_downloads_and_shows_how_far_it_is() {
    let (mut window, outside) = model_tab(false);
    card(&window).click();
    window.run();
    assert_eq!(outside.take_effects(), [Effect::DownloadModel]);
    assert!(card_name(&window).ends_with(", 0%"));

    let total = models::DEFAULT_MODEL.bytes;
    let bar = |window: &Window| {
        let blue_500 = Color32::from_rgb(0x2b, 0x7f, 0xff);
        let shapes = window.output().shapes.iter();
        let bars = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == blue_500 => Some(rect.rect.width()),
            _ => None,
        });
        bars.sum::<f32>()
    };
    let done = total / 4;
    outside.report(Event::DownloadProgress { done, total });
    window.run();
    assert!(card_name(&window).ends_with(", 25%"));
    assert!((bar(&window) - 20.0).abs() < 0.1, "a quarter of 80 points");

    // Another tap does nothing
    card(&window).click();
    window.run();
    assert_eq!(outside.take_effects(), []);

    outside.report(Event::DownloadFinished(Ok(())));
    window.run();
    assert!(card_name(&window).ends_with(", ● Aktywny"));
    let blue_400 = Color32::from_rgb(0x51, 0xa2, 0xff);
    assert_eq!(color_of(&window, "● Aktywny"), blue_400);
    assert_eq!(color_of(&window, "Qwen 3.5 2B (Alibaba)"), blue_400);
    window.get_by_label("Refresh");
    window.get_by_label("No unread emails to summarize");
}

#[test]
fn a_download_can_be_cancelled() {
    let (mut window, outside) = model_tab(false);
    card(&window).click();
    window.run();
    outside.take_effects();

    press(&mut window, "Anuluj");
    assert_eq!(outside.take_effects(), [Effect::CancelDownload]);
    assert!(window.query_by_label("Anuluj").is_none(), "only once");
    outside.report(Event::DownloadCancelled);
    window.run();
    assert!(card_name(&window).ends_with(", Pobierz"));
    assert!(window.query_by_label("Błąd pobierania").is_none());
}

#[test]
fn after_an_error_the_card_can_be_tapped_again() {
    let (mut window, outside) = model_tab(false);
    card(&window).click();
    window.run();
    outside.take_effects();
    let message = "Brak połączenia z internetem";
    outside.report(Event::DownloadFinished(Err(message.into())));
    window.run();
    let title = window.get_by_label("Błąd pobierania").rect();
    assert!(title.top() >= card(&window).rect().bottom());
    assert!(window.get_by_label(message).rect().top() >= title.bottom());
    let red_400 = Color32::from_rgb(0xff, 0x64, 0x67);
    assert_eq!(color_of(&window, "Błąd pobierania"), red_400);

    card(&window).click();
    window.run();
    assert_eq!(outside.take_effects(), [Effect::DownloadModel]);
    assert!(window.query_by_label("Błąd pobierania").is_none());
}

/// Holds the pointer on the card for this many quarters of a second, one or
/// more. A frame takes one.
fn hold(window: &mut Window, quarters: usize) {
    let at = card(window).rect().center();
    window.hover_at(at);
    window.drag_at(at);
    window.run_steps(quarters);
    window.drop_at(at);
    window.run();
}

#[test]
fn holding_the_card_never_downloads_the_model() {
    let (mut window, outside) = model_tab(false);
    for quarters in [2, 3, 4, 12] {
        hold(&mut window, quarters);
        assert_eq!(outside.take_effects(), [], "{quarters} quarters");
        assert!(window.query_by_label(QUESTION).is_none());
    }
    hold(&mut window, 1);
    assert_eq!(outside.take_effects(), [Effect::DownloadModel]);
}

/// The pointer may stay down as long as it likes.
#[test]
fn holding_the_card_asks_only_once() {
    let (mut window, outside) = model_tab(true);
    let at = card(&window).rect().center();
    window.hover_at(at);
    window.drag_at(at);
    window.run_steps(4);
    window.get_by_label(QUESTION);
    window.key_press(egui::Key::Escape);
    window.run_steps(12);
    assert!(window.query_by_label(QUESTION).is_none());
    window.drop_at(at);
    window.run();
    assert!(window.query_by_label(QUESTION).is_none());
    assert_eq!(outside.take_effects(), []);

    hold(&mut window, 4);
    window.get_by_label(QUESTION);
}

/// Nothing moves under a finger that holds, so nothing else would draw a frame.
#[test]
fn the_window_wakes_up_when_a_hold_is_long_enough() {
    let (mut window, outside) = setup(PHONE)
        .with_mailbox(mail_app_core::Mailbox::default())
        .configure(|builder| builder.with_step_dt(0.1))
        .open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    select_tab(&mut window, "Summary");
    window.run();
    let at = card(&window).rect().center();
    window.hover_at(at);
    window.drag_at(at);
    // The press, the frame that follows every event, and a quiet one
    window.run_steps(3);
    let root = &window.output().viewport_output[&egui::ViewportId::ROOT];
    let delay = root.repaint_delay.as_secs_f32();
    assert!((0.2..=0.3).contains(&delay), "{delay}");
}

/// The model needs the processor, so a frame can be late.
#[test]
fn a_hold_counts_when_no_frame_fell_into_it() {
    let (mut window, outside) = setup(PHONE)
        .with_mailbox(mail_app_core::Mailbox::default())
        .configure(|builder| builder.with_step_dt(0.6))
        .open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    select_tab(&mut window, "Summary");
    window.run();
    let at = card(&window).rect().center();
    window.hover_at(at);
    window.drag_at(at);
    window.drop_at(at);
    window.run();
    window.get_by_label(QUESTION);
}

#[test]
fn holding_the_card_asks_and_no_keeps_the_model() {
    let (mut window, outside) = model_tab(true);
    hold(&mut window, 1);
    assert!(window.query_by_label(QUESTION).is_none(), "that was a tap");

    hold(&mut window, 4);
    window.get_by_role_and_label(Role::Dialog, "Usuń model");
    window.get_by_label(QUESTION);
    press(&mut window, "Anuluj");
    assert!(window.query_by_label(QUESTION).is_none());
    assert!(card_name(&window).ends_with(", ● Aktywny"));
    assert_eq!(outside.take_effects(), []);
}

#[test]
fn a_right_click_asks_and_yes_deletes_the_model() {
    let (mut window, outside) = model_tab(true);
    card(&window).click_secondary();
    window.run();
    window.get_by_label(QUESTION);
    press(&mut window, "Usuń");
    assert_eq!(outside.take_effects(), [Effect::DeleteModel]);
    assert!(window.query_by_label(QUESTION).is_none());
    window.run();
    assert!(card_name(&window).ends_with(", Pobierz"));
}

#[test]
fn a_tap_beside_the_question_means_no() {
    let (mut window, outside) = model_tab(true);
    card(&window).click_secondary();
    window.run();
    window.hover_at(egui::pos2(10.0, 10.0));
    window.drag_at(egui::pos2(10.0, 10.0));
    window.drop_at(egui::pos2(10.0, 10.0));
    window.run();
    assert!(window.query_by_label(QUESTION).is_none());
    assert_eq!(outside.take_effects(), []);
}

#[test]
fn the_question_hides_the_open_mail_without_a_reload() {
    let mut mailbox = mail_app_core::demo_mailbox(&clock());
    mailbox.threads.iter_mut().for_each(|it| it.is_read = true);
    let (mut window, outside) = setup(DESKTOP).with_mailbox(mailbox).open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    open(&mut window, "Code review");
    select_tab(&mut window, "Summary");
    window.run();
    let Some(Call::Place(area)) = outside.take_calls().pop() else {
        panic!("not placed");
    };

    card(&window).click_secondary();
    window.run();
    window.get_by_label(QUESTION);
    assert_eq!(outside.take_calls(), [Call::Hide]);
    press(&mut window, "Anuluj");
    assert_eq!(outside.take_calls(), [Call::Place(area)]);
}

#[test]
fn only_a_model_at_rest_can_be_deleted() {
    // Not there
    let (mut window, _) = model_tab(false);
    hold(&mut window, 4);
    assert!(window.query_by_label(QUESTION).is_none());

    // Writing
    let (mut window, outside) = setup(TALL_PHONE).open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    select_tab(&mut window, "Summary");
    card(&window).click_secondary();
    window.run_steps(4);
    assert!(window.query_by_label(QUESTION).is_none());
}
