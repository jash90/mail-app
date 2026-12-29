//! The list of the Inbox tab, with the demo mailbox.

mod support;

use egui::Color32;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use jiff::ToSpan as _;
use mail_app_core::{Mailbox, demo_mailbox};
use support::*;

const BUNDLE: &str = "Kurier Przykładowy, 2, Paczka czeka w automacie paczkowym, 14:03";

/// The texts of a line of the list, by its subject.
fn painted_line(window: &Window, subject: &str) -> Vec<Painted> {
    let rect = line(window, subject).rect();
    let mut texts = painted(window);
    texts.retain(|it| rect.contains_rect(it.rect));
    texts
}

#[test]
fn it_shows_days_senders_subjects_and_times() {
    let (window, _) = setup(TALL_PHONE).open();
    let rows = list(&window);
    assert_eq!(
        rows[..17],
        [
            "# Today",
            "Katarzyna Zielińska, Spotkanie zespołu przeniesione na czwartek 14:00, 08:18",
            "Piotr Wiśniewski, Code review: moduł płatności, 07:55",
            "Sklep Przykładowy, Sklep Przykładowy – zamówienie wysłane, 07:42",
            "Anna Nowak, Zdjęcia z Mazur 📸, 07:10",
            "Bank Przykładowy, Nowe zasady logowania do bankowości internetowej, 06:30",
            "# Yesterday",
            "Miejska Biblioteka Przykładowa, Przypomnienie: termin zwrotu książek mija za 3 dni, 10:05",
            "Przykładowy Dom i Ogród, Zimowy przegląd ogrodu, 09:30",
            "Firma Testowa sp. z o.o., Faktura VAT nr FT/0118 – usługi hostingowe, 09:12",
            "# Sat 26 Dec",
            "Tomasz Lewandowski, Oferta na nową stronę – poprawki, 17:20",
            BUNDLE,
            "Przykładowy Tygodnik Tech, Tydzień w technologii: AI na urządzeniu i bezpieczne hasła, 07:00",
            "# Fri 25 Dec",
            "Magdalena Wójcik, Urodziny Ani – składka na prezent, 21:00",
            "Energia Przykładowa, Twój rachunek za energię jest gotowy, 07:15",
        ]
    );
    let days = rows.iter().filter(|row| row.starts_with('#')).count();
    assert_eq!((days, rows.len()), (14, 14 + 32));

    window.get_by_role_and_label(Role::Heading, "Inbox");
    window.get_by_role_and_label(Role::Heading, "All mail 33");
}

#[test]
fn a_line_is_painted_like_in_the_current_app() {
    let (window, _) = setup(PHONE).open();
    let texts = painted_line(&window, "Code review");
    let [sender, time, subject] = &texts[..] else {
        panic!("{} texts", texts.len());
    };
    assert_eq!(sender.text, "Piotr Wiśniewski");
    assert_eq!((sender.color, sender.weight), (Color32::WHITE, 700.0));
    assert_eq!(time.text, "07:55");
    assert_eq!(subject.text, "Code review: moduł płatności");
    let zinc_400 = Color32::from_rgb(0x9f, 0x9f, 0xa9);
    assert_eq!((time.color, subject.color), (zinc_400, zinc_400));

    let line = line(&window, "Code review").rect();
    assert_eq!((line.height(), line.width()), (57.0, PHONE[0]));
    assert_eq!((sender.rect.left(), subject.rect.left()), (20.0, 20.0));
    assert_eq!(time.rect.right(), PHONE[0] - 20.0);
}

#[test]
fn a_long_sender_leaves_room_for_the_time() {
    let mut mailbox = demo_mailbox(&clock());
    for thread in &mut mailbox.threads {
        for person in &mut thread.participants {
            person.name = Some("Wspólnota Mieszkaniowa ".repeat(5));
        }
    }
    let (window, _) = setup(PHONE).with_mailbox(mailbox).open();
    let texts = painted_line(&window, "Code review");
    assert!(texts[0].rect.right() + 8.0 <= texts[1].rect.left());
}

#[test]
fn a_bundle_opens_and_closes() {
    let (mut window, _) = setup(TALL_PHONE).open();
    let closed = list(&window);
    let is_open = |window: &Window| {
        let node = line(window, "Kurier Przykładowy, 2,");
        node.accesskit_node().data().is_expanded()
    };
    assert_eq!(is_open(&window), Some(false));

    open(&mut window, BUNDLE);
    assert_eq!(is_open(&window), Some(true));
    let mut opened = closed.clone();
    opened.splice(
        13..13,
        [
            "Kurier Przykładowy, Paczka czeka w automacie paczkowym, 14:03".to_owned(),
            "Kurier Przykładowy, Kurier dostarczy dziś Twoją paczkę, 07:20".to_owned(),
        ],
    );
    assert_eq!(list(&window), opened);

    // The bundle has said who it is from
    let texts = painted_line(&window, "Kurier dostarczy");
    assert_eq!(texts.len(), 1);
    assert_eq!(texts[0].text, "Kurier dostarczy dziś Twoją paczkę");
    assert_eq!(texts[0].rect.left(), 36.0);

    open(&mut window, BUNDLE);
    assert_eq!(is_open(&window), Some(false));
    assert_eq!(list(&window), closed);
}

#[test]
fn opening_a_mail_makes_its_line_normal() {
    let (mut window, _) = setup(PHONE).open();
    open(&mut window, "Code review");
    press(&mut window, "Close");
    let texts = painted_line(&window, "Code review");
    let zinc_300 = Color32::from_rgb(0xd4, 0xd4, 0xd8);
    assert_eq!((texts[0].color, texts[0].weight), (zinc_300, 500.0));
    let other = painted_line(&window, "Spotkanie");
    assert_eq!(other[0].weight, 700.0);
}

#[test]
fn the_place_in_the_list_survives_a_thread_and_the_other_tab() {
    let (mut window, _) = setup(PHONE).open();
    let top = line(&window, "Spotkanie").rect().top();
    scroll(&mut window, 700.0);
    assert!(find_line(&window, "Spotkanie").is_none_or(|it| it.rect().bottom() < 0.0));
    let subject = "Kino w sobotę?";
    let place = line(&window, subject).rect();
    assert!(place.top() > 116.0 && place.bottom() < PHONE[1] - 49.0);

    open(&mut window, subject);
    assert!(find_line(&window, subject).is_none());
    press(&mut window, "Close");
    assert_eq!(line(&window, subject).rect(), place);

    select_tab(&mut window, "Summary");
    assert!(find_line(&window, subject).is_none());
    select_tab(&mut window, "Inbox");
    assert_eq!(line(&window, subject).rect(), place);

    // The heading of the list stays while it scrolls
    assert!(window.get_by_label("All mail 33").rect().bottom() <= 116.0);
    scroll(&mut window, -700.0);
    assert_eq!(line(&window, "Spotkanie").rect().top(), top);
}

/// The demo mailbox with this many more threads, five a day.
fn mailbox_with(count: usize) -> Mailbox {
    let mut mailbox = demo_mailbox(&clock());
    let pattern = mailbox.threads[0].clone();
    for number in 0..count {
        let mut thread = pattern.clone();
        thread.id = format!("more_{number}");
        thread.subject = format!("Mail {number}");
        thread.participants[0].email = format!("{number}@example.com");
        let hours = i64::try_from(number / 5 * 24 + number % 5).unwrap();
        thread.last_message_at = clock().now - 480.hours() - hours.hours();
        mailbox.threads.push(thread);
    }
    mailbox
}

#[test]
fn a_frame_costs_the_same_with_twenty_thousand_threads() {
    let look = |count: usize| {
        let (mut window, _) = setup(PHONE).with_mailbox(mailbox_with(count)).open();
        let top = window.output().shapes.len();
        scroll(&mut window, 1500.0);
        let middle = (window.output().shapes.len(), list(&window).len());
        // Further than any list is long
        scroll(&mut window, 10_000_000.0);
        let rows = list(&window);
        (top, middle, rows)
    };
    let (top, middle, rows) = look(100);
    assert!(top < 120 && middle.1 < 25, "{top} {middle:?}");
    assert!(rows.last().unwrap().contains("Mail 99,"), "{rows:?}");

    let (big_top, big_middle, rows) = look(20_000);
    assert_eq!((big_top, big_middle), (top, middle));
    assert!(rows.last().unwrap().contains("Mail 19999,"), "{rows:?}");
    assert!(rows.len() < 25, "{}", rows.len());
}
