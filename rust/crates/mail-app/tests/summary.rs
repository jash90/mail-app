//! The Summary tab with a model that is there.

mod support;

use egui::accesskit::Role;
use egui::{Color32, Rect};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use mail_app_core::{Effect, Event, Mailbox, demo_mailbox};
use support::*;

const FIRST: &str = "Spotkanie zespołu przeniesione na czwartek 14:00";

/// The demo mailbox with only this many unread mails.
fn unread(count: usize) -> Mailbox {
    let mut mailbox = demo_mailbox(&clock());
    let mut threads: Vec<_> = mailbox.threads.iter_mut().collect();
    threads.sort_by_key(|it| std::cmp::Reverse(it.last_message_at));
    let unread = threads.iter_mut().filter(|it| !it.is_read);
    unread.skip(count).for_each(|it| it.is_read = true);
    mailbox
}

/// The Summary tab, with a model that has nothing to do yet.
fn summary_tab(size: [f32; 2], mailbox: Mailbox) -> (Window, Outside) {
    let (mut window, outside) = setup(size).with_mailbox(mailbox).open();
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    assert_eq!(outside.take_effects(), [], "nobody asked for summaries yet");
    select_tab(&mut window, "Summary");
    (window, outside)
}

fn answer(window: &mut Window, outside: &Outside, job: u64, result: Result<&str, &str>) {
    let result = result.map(str::to_owned).map_err(str::to_owned);
    outside.report(Event::SummaryFinished { job, result });
    window.run_steps(3);
}

fn spinners(window: &Window) -> usize {
    window.query_all_by_role(Role::ProgressIndicator).count()
}

#[test]
fn cards_are_written_one_by_one() {
    let (mut window, outside) = summary_tab(TALL_PHONE, unread(3));
    window.get_by_role_and_label(Role::Heading, "AI Summary");
    window.get_by_label("Summarizing 1 of 3…");
    window.get_by_label("Katarzyna Zielińska");
    window.get_by_label(FIRST);
    assert_eq!(spinners(&window), 4, "one in the banner, one in each card");

    let first = outside.take_job();
    answer(&mut window, &outside, first, Ok("Czwartek o 14:00."));
    window.get_by_label("Czwartek o 14:00.");
    window.get_by_label("Summarizing 2 of 3…");
    assert_eq!(spinners(&window), 3);

    let second = outside.take_job();
    answer(&mut window, &outside, second, Err("Brak pamięci"));
    window.get_by_label("Error: Brak pamięci");
    window.get_by_label("Summarizing 3 of 3…");

    let third = outside.take_job();
    answer(&mut window, &outside, third, Ok("Paczka jest w drodze."));
    assert_eq!(outside.take_effects(), [Effect::ReleaseModel]);
    assert_eq!(spinners(&window), 0);
    assert!(window.query_by_label_contains("Summarizing").is_none());
    window.run();

    press(&mut window, "Retry");
    assert!(window.query_by_label_contains("Error").is_none());
    assert_eq!(spinners(&window), 1);
    let again = outside.take_job();
    answer(&mut window, &outside, again, Ok("Kod jest gotowy."));
    window.get_by_label("Kod jest gotowy.");
    assert!(window.query_by_label("Retry").is_none());
}

#[test]
fn a_card_looks_like_in_the_current_app() {
    let (mut window, outside) = summary_tab(PHONE, unread(1));
    let job = outside.take_job();
    answer(&mut window, &outside, job, Ok("Czwartek o 14:00."));
    let texts = painted(&window);
    let text = |text: &str| texts.iter().find(|it| it.text == text).unwrap();

    let sender = text("Katarzyna Zielińska");
    let indigo_400 = Color32::from_rgb(0x7c, 0x86, 0xff);
    assert_eq!((sender.color, sender.weight), (indigo_400, 600.0));
    let subject = text(FIRST);
    assert_eq!((subject.color, subject.weight), (Color32::WHITE, 500.0));
    let summary = text("Czwartek o 14:00.");
    assert_eq!(summary.color, Color32::from_rgb(0xd4, 0xd4, 0xd8));
    // 16 points to the edge and 16 within the card
    assert_eq!(sender.rect.left_top(), egui::pos2(32.0, 64.0 + 16.0));
    assert_eq!(subject.rect.top(), sender.rect.bottom() + 4.0);
    assert_eq!(summary.rect.top(), subject.rect.bottom() + 8.0);
}

#[test]
fn a_long_subject_takes_two_lines_and_a_long_summary_all_it_needs() {
    let mut mailbox = unread(1);
    let words = "Bardzo długi temat wiadomości ".repeat(10);
    for thread in &mut mailbox.threads {
        thread.subject = words.trim().to_owned();
    }
    let (mut window, outside) = summary_tab(PHONE, mailbox);
    let job = outside.take_job();
    let summary = "Zdanie numer jeden jest tutaj. ".repeat(16);
    answer(&mut window, &outside, job, Ok(&summary));
    let texts = painted(&window);
    let tall = |start: &str| {
        let text = texts.iter().find(|it| it.text.starts_with(start));
        text.unwrap().rect.height()
    };
    assert_eq!(tall("Bardzo długi"), 48.0);
    assert!(tall("Zdanie numer") > 160.0);
}

#[test]
fn without_unread_mail_there_is_nothing_to_summarize() {
    let (mut window, outside) = summary_tab(PHONE, unread(0));
    assert_eq!(outside.take_effects(), []);
    window.run();
    let title = window.get_by_label("No unread emails to summarize").rect();
    let hint = "Unread inbox emails will appear here with AI summaries";
    let hint = window.get_by_label(hint).rect();
    let middle = PHONE[0] / 2.0;
    assert!((title.center().x - middle).abs() < 1.0);
    assert!((hint.center().x - middle).abs() < 1.0);
    assert!(title.bottom() < hint.top());
    assert!(window.query_by_role(Role::ScrollBar).is_none(), "it fits");
    // The model is at the end, in sight
    let card = window.get_by_label_contains("● Aktywny").rect();
    assert!(card.top() > hint.bottom() && card.bottom() < PHONE[1] - 49.0);
}

#[test]
fn in_the_smallest_window_nothing_touches() {
    for size in [[360.0, 480.0], [320.0, 480.0], [360.0, 520.0]] {
        let (mut window, _) = summary_tab(size, unread(0));
        window.run();
        let below = window.get_by_label_contains("Dotknij aby pobrać").rect();
        let above = "Unread inbox emails will appear here with AI summaries";
        let above = window.get_by_label(above).rect();
        assert!(below.top() - above.bottom() >= 16.0, "{above} {below}");
    }
}

#[test]
fn it_waits_until_it_is_known_whether_there_is_a_model() {
    let (mut window, outside) = setup(PHONE).open();
    select_tab(&mut window, "Summary");
    let waiting = window.query_all_by_label("Selecting most important emails…");
    assert_eq!(waiting.count(), 2, "in the banner and in the middle");
    assert_eq!(spinners(&window), 2);
    assert!(window.query_by_label("Refresh").is_none());
    assert!(window.query_by_label_contains("Pobierz").is_none());
    assert!(window.query_by_role(Role::ScrollBar).is_none(), "it fits");

    outside.report(Event::ModelChecked { installed: true });
    window.run_steps(3);
    window.get_by_label("Summarizing 1 of 9…");
}

#[test]
fn refresh_starts_again() {
    let (mut window, outside) = summary_tab(PHONE, unread(2));
    let first = outside.take_job();
    answer(&mut window, &outside, first, Err("Brak pamięci"));
    let second = outside.take_job();

    press(&mut window, "Refresh");
    window.get_by_label("Summarizing 1 of 2…");
    assert!(window.query_by_label_contains("Error").is_none());
    let effects = outside.take_effects();
    assert_eq!(effects[0], Effect::StopSummary { job: second });
    assert!(matches!(effects[1], Effect::Summarize { .. }));
}

#[test]
fn a_mail_that_was_opened_has_no_card_any_more() {
    let (mut window, outside) = summary_tab(DESKTOP, unread(2));
    let job = outside.take_job();
    answer(&mut window, &outside, job, Ok("Czwartek o 14:00."));
    select_tab(&mut window, "Inbox");
    line(&window, "Spotkanie").click();
    window.run_steps(4);
    select_tab(&mut window, "Summary");
    assert!(window.query_by_label("Czwartek o 14:00.").is_none());
    window.get_by_role_and_label(Role::Heading, FIRST);
}

#[test]
fn all_cards_can_be_reached_by_scrolling() {
    let (mut window, outside) = summary_tab(PHONE, unread(9));
    for number in 1..=9 {
        let job = outside.take_job();
        let summary = format!("Podsumowanie numer {number}. ").repeat(6);
        answer(&mut window, &outside, job, Ok(&summary));
        if number == 9 {
            break;
        }
    }
    window.run();
    let list = Rect::from_min_max(egui::pos2(0.0, 64.0), egui::pos2(PHONE[0], PHONE[1] - 49.0));
    let card = window.get_by_label_contains("● Aktywny");
    assert!(card.rect().top() > list.bottom());
    card.scroll_to_me();
    window.run();
    let card = window.get_by_label_contains("● Aktywny");
    assert!(list.contains_rect(card.rect()), "{:?}", card.rect());
    assert_eq!(card.accesskit_node().role(), Role::Button);
}

/// eframe draws nothing while a window is hidden, but it calls `logic`.
#[test]
fn the_model_goes_on_while_the_window_is_hidden() {
    use eframe::App as _;
    let (mut window, outside) = summary_tab(PHONE, unread(2));
    let job = outside.take_job();
    let result = Ok("Czwartek o 14:00.".to_owned());
    outside.report(Event::SummaryFinished { job, result });
    let (ctx, mut frame) = (window.ctx.clone(), eframe::Frame::_new_kittest());
    window.state_mut().logic(&ctx, &mut frame);
    assert_eq!(outside.take_job(), job + 1);
}

#[test]
fn the_model_stops_when_the_program_ends() {
    use eframe::App as _;
    struct Worker {
        _is_alive: std::rc::Rc<()>,
    }
    impl mail_app::worker::ModelWorker for Worker {
        fn run(&mut self, _: Effect) {}
        fn take_events(&mut self) -> Vec<Event> {
            Vec::new()
        }
    }
    let is_alive = std::rc::Rc::new(());
    let worker = Box::new(Worker {
        _is_alive: is_alive.clone(),
    });
    let shell = Outside::default().shell();
    let mut window = egui_kittest::Harness::builder().build_eframe(|cc| {
        mail_app::MailWindow::with_parts(cc, shell, unread(0), worker, Box::new(clock))
    });
    assert_eq!(std::rc::Rc::strong_count(&is_alive), 2);
    window.state_mut().on_exit();
    assert_eq!(std::rc::Rc::strong_count(&is_alive), 1);
    // A last frame may still come
    window.run();
}
