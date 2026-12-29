//! One column on a phone, two in a wide window.

mod support;

use egui::accesskit::Role;
use egui::{Color32, Rect, Shape, pos2};
use egui_kittest::kittest::Queryable as _;
use support::*;

const SUBJECT: &str = "Code review: moduł płatności";

/// The rectangles of one colour that were painted in the last frame.
fn filled(window: &Window, color: Color32) -> Vec<Rect> {
    let shapes = window.output().shapes.iter();
    shapes
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
            _ => None,
        })
        .collect()
}

const ZINC_800: Color32 = Color32::from_rgb(0x27, 0x27, 0x2a);
const ZINC_900: Color32 = Color32::from_rgb(0x18, 0x18, 0x1b);

#[test]
fn on_a_phone_a_thread_covers_everything() {
    let (mut window, _) = setup(PHONE).open();
    window.get_by_role_and_label(Role::Tab, "Summary");
    open(&mut window, SUBJECT);
    assert!(window.query_by_role(Role::Tab).is_none());
    assert_eq!(list(&window), Vec::<String>::new());
    let subject = window.get_by_role_and_label(Role::Heading, SUBJECT).rect();
    let close = window.get_by_label("Close").rect();
    // Both leave 16 points to the edge and to each other what is left
    assert!(subject.left() >= 16.0 && subject.right() <= close.center().x - 20.0);
    assert_eq!(close.center(), pos2(PHONE[0] - 16.0 - 20.0, 36.0));
}

#[test]
fn a_wide_window_keeps_the_list_beside_the_thread() {
    let (mut window, outside) = setup(DESKTOP).open();
    assert_eq!(window.query_all_by_role(Role::Tab).count(), 2);
    let column = line(&window, SUBJECT).rect().width();
    assert_eq!(column, 396.0, "36 % of 1100");
    let separator = Rect::from_min_max(pos2(396.0, 0.0), pos2(397.0, DESKTOP[1]));
    assert!(filled(&window, ZINC_800).contains(&separator));
    // Nothing is open yet: an envelope in the middle of what is left
    let envelope = painted(&window);
    let envelope = envelope.iter().find(|it| it.text == "\u{e086}").unwrap();
    assert_eq!(envelope.color, ZINC_800);
    assert_eq!(envelope.rect.center().x, (397.0 + DESKTOP[0]) / 2.0);

    open(&mut window, SUBJECT);
    assert!(!has_text(&window, "\u{e086}"));
    let row = line(&window, SUBJECT).rect();
    assert!(filled(&window, ZINC_900).contains(&row), "it stands out");
    let Some(Call::Place(area)) = outside.take_calls().pop() else {
        panic!("not placed");
    };
    assert_eq!(area.rect.left(), 397.0);
    assert_eq!(area.rect.max, pos2(DESKTOP[0], DESKTOP[1]));

    // Another tap on the line changes nothing, the other tab neither
    open(&mut window, SUBJECT);
    select_tab(&mut window, "Summary");
    window.get_by_role_and_label(Role::Heading, SUBJECT);
    assert_eq!(outside.take_calls(), []);

    select_tab(&mut window, "Inbox");
    open(&mut window, "Faktura VAT nr FT/0118");
    assert_eq!(outside.take_pages().len(), 1);
    assert!(!filled(&window, ZINC_900).contains(&row));
}

#[test]
fn the_left_column_has_a_least_and_a_greatest_width() {
    for (width, column) in [(840.0, 340.0), (1000.0, 360.0), (1600.0, 420.0)] {
        let (window, _) = setup([width, 600.0]).open();
        assert_eq!(line(&window, SUBJECT).rect().width(), column, "{width}");
    }
}

#[test]
fn turning_the_device_does_not_load_the_page_again() {
    let (mut window, outside) = setup(PHONE).open();
    open(&mut window, SUBJECT);
    assert_eq!(outside.take_pages().len(), 1);

    for (width, height, left) in [
        (852.0, 393.0, 341.0),
        (839.0, 700.0, 0.0),
        (840.0, 700.0, 341.0),
    ] {
        window.set_size([width, height].into());
        window.run();
        let calls = outside.take_calls();
        let [Call::Place(area)] = &calls[..] else {
            panic!("only a new place at {width}, got {calls:?}");
        };
        assert_eq!(area.rect.left(), left);
        assert_eq!(area.rect.max, pos2(width, height));
    }

    window.set_size(PHONE.into());
    window.run();
    press(&mut window, "Close");
    assert_eq!(outside.take_pages(), [""], "emptied, not loaded");
}

#[test]
fn the_place_in_the_list_survives_the_change_of_the_layout() {
    let (mut window, _) = setup(PHONE).open();
    line(&window, "Oferta na nową stronę").scroll_to_me();
    window.run();
    let place = line(&window, "Oferta na nową stronę").rect().top();
    window.set_size([900.0, PHONE[1]].into());
    window.run();
    assert_eq!(line(&window, "Oferta na nową stronę").rect().top(), place);
}

#[test]
fn a_thread_without_a_web_view_shows_its_text() {
    for size in [PHONE, DESKTOP] {
        let (mut window, _) = setup(size).without_web_view().open();
        open(&mut window, "Zimowy przegląd ogrodu");
        window.get_by_label_contains("W styczniu ogród odpoczywa");
        let texts = painted(&window);
        let badge = texts.iter().find(|it| it.text == "Newsletter").unwrap();
        assert_eq!(badge.color, Color32::from_rgb(0xa3, 0xb3, 0xff));
        window.get_by_label("22h ago");
        window.get_by_label("Close");
    }
}

#[test]
fn a_lost_web_view_leaves_the_text_of_the_thread() {
    let (mut window, outside) = setup(PHONE).open();
    open(&mut window, "Zimowy przegląd ogrodu");
    assert_eq!(outside.take_calls().len(), 2, "loaded and placed");
    let text = "W styczniu ogród odpoczywa";
    assert!(window.query_by_label_contains(text).is_none());

    outside.lose_web_view();
    window.run_steps(1);
    window.get_by_label_contains(text);
    press(&mut window, "Close");
    open(&mut window, "Zimowy przegląd ogrodu");
    window.get_by_label_contains(text);
    assert_eq!(outside.take_calls(), [], "nothing more is asked of it");
}

#[test]
fn the_text_of_a_thread_says_who_answered_and_what_answered_itself() {
    let (mut window, _) = setup(TALL_PHONE).without_web_view().open();
    open(&mut window, "Plan sprintu i podział zadań");
    let texts = painted(&window);
    let top = |text: &str| {
        let message = texts.iter().find(|it| it.text.contains(text));
        message.expect(text).rect.top()
    };
    let order = [
        "plan na najbliższy sprint",
        "jestem na urlopie",
        "Biorę statystyki",
    ];
    let order = order.map(top);
    assert!(order.is_sorted(), "{order:?}");

    let badge = texts.iter().find(|it| it.text == "Auto-reply").unwrap();
    assert_eq!(badge.color, Color32::from_rgb(0xff, 0xd2, 0x30));
    // The line below the user's own mail stands at the right and is bluish
    let times: Vec<_> = texts.iter().filter(|it| it.text == "5d ago").collect();
    let is_right = |rect: Rect| (rect.right() - (PHONE[0] - 16.0)).abs() < 0.5;
    let looks = times.iter().map(|it| (it.color, is_right(it.rect)));
    let gray = Color32::from_rgb(0x99, 0xa1, 0xaf);
    let indigo = Color32::from_rgb(0xc6, 0xd2, 0xff);
    assert_eq!(
        looks.collect::<Vec<_>>(),
        [(gray, false), (gray, false), (indigo, true)]
    );
}

#[test]
fn icons_stand_in_the_middle_of_their_places() {
    let (mut window, _) = setup(PHONE)
        .configure(|builder| builder.with_pixels_per_point(3.0))
        .open();
    // How large the ink of an icon is. Its text is a character of the font
    let centered = |window: &Window, icon: &str, place: Rect| {
        let shapes = window.output().shapes.iter();
        let mut inks = shapes.filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == icon => {
                Some(text.galley.mesh_bounds.translate(text.pos.to_vec2()))
            }
            _ => None,
        });
        let ink = inks.find(|ink| place.contains_rect(*ink)).expect("an icon");
        let off = ink.center() - place.center();
        assert!(off.abs().max_elem() <= 0.5, "{ink:?} in {place:?}");
        ink.size()
    };
    let inbox = window.get_by_role_and_label(Role::Tab, "Inbox").rect();
    let folder = centered(&window, "\u{e089}", inbox);
    assert!((folder.x - 25.0).abs() < 1.0, "{folder}");

    open(&mut window, SUBJECT);
    let close = window.get_by_label("Close").rect();
    let circle = centered(&window, "\u{e082}", close);
    assert!(
        (circle - egui::vec2(24.0, 24.0)).abs().max_elem() < 1.0,
        "{circle}"
    );
}
