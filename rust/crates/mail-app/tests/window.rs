//! What the window asks of a web view, seen by one that writes the calls down.

mod support;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use mail_app::{MailWindow, WebArea};
use std::cell::Cell;
use std::rc::Rc;
use support::*;

const WIDTH: f32 = PHONE[0];
const HEIGHT: f32 = PHONE[1];
const NEWSLETTER: &str = "Zimowy przegląd ogrodu";

/// The only call since the last look, which has to be about the place.
fn moved_to(outside: &Outside) -> WebArea {
    match &outside.take_calls()[..] {
        [Call::Place(area)] => *area,
        other => panic!("expected one new place, got {other:?}"),
    }
}

/// Where the page went, after it was loaded.
fn placed(outside: &Outside) -> WebArea {
    match outside.take_calls().pop() {
        Some(Call::Place(area)) => area,
        other => panic!("not placed: {other:?}"),
    }
}

#[test]
fn a_page_is_loaded_once_and_placed_below_the_header() {
    let (mut window, outside) = setup(PHONE)
        .configure(|builder| builder.with_pixels_per_point(2.0))
        .open();
    assert_eq!(outside.take_calls(), [], "the list needs no web view");

    open(&mut window, NEWSLETTER);
    let calls = outside.take_calls();
    let [Call::Load(page), Call::Place(area)] = &calls[..] else {
        panic!("{calls:?}");
    };
    assert!(page.contains("Trzy zadania na ten tydzień"));
    assert_eq!(area.scale, 2.0);
    let close = window.get_by_label("Close").rect();
    assert!(area.rect.top() >= close.bottom());
    assert!(area.rect.top() <= close.bottom() + 40.0);
    assert_eq!(area.rect.x_range(), egui::Rangef::new(0.0, WIDTH));
    assert_eq!(area.rect.bottom(), HEIGHT);

    window.hover_at(area.rect.center());
    window.run_steps(5);
    assert_eq!(outside.take_calls(), [], "nothing changed");
}

#[test]
fn closing_hides_the_page_and_leaves_nothing_of_it() {
    let (mut window, outside) = setup(PHONE).open();
    open(&mut window, NEWSLETTER);
    outside.take_calls();

    press(&mut window, "Close");
    assert_eq!(
        outside.take_calls(),
        [Call::Hide, Call::Load(String::new())]
    );
    window.run_steps(3);
    assert_eq!(outside.take_calls(), []);

    open(&mut window, NEWSLETTER);
    assert!(matches!(
        &outside.take_calls()[..],
        [Call::Load(_), Call::Place(_)]
    ));
}

#[test]
fn the_page_holds_all_messages_of_the_thread_in_order() {
    let (mut window, outside) = setup(PHONE).open();
    open(&mut window, "Code review");
    let page = outside.take_pages().concat();
    let at = |text| page.find(text).expect(text);
    assert!(at("wrzuciłem zmiany") < at("przejrzę jutro do południa"));
    assert!(at("przejrzę jutro do południa") < at("Poprawiłem ponawianie"));
}

#[test]
fn the_page_follows_the_size_and_the_safe_area() {
    let (mut window, outside) = setup(PHONE).open();
    open(&mut window, NEWSLETTER);
    let before = placed(&outside);

    window.set_size([600.0, 500.0].into());
    window.run();
    let resized = moved_to(&outside);
    assert_eq!(resized.rect.max, egui::pos2(600.0, 500.0));
    assert_eq!(resized.rect.min, before.rect.min);

    let bars = egui::Margin {
        left: 10,
        right: 20,
        top: 40,
        bottom: 30,
    };
    window.input_mut().safe_area_insets = Some(egui::SafeAreaInsets(bars.into()));
    window.run();
    let inside = moved_to(&outside);
    assert_eq!(inside.rect.max, egui::pos2(580.0, 470.0));
    assert_eq!(
        inside.rect.min,
        before.rect.min + egui::vec2(10.0, 40.0),
        "the header moved down as well"
    );
}

#[test]
fn a_zoomed_window_still_gives_points_of_the_platform() {
    let (mut window, outside) = setup(PHONE)
        .configure(|builder| builder.with_pixels_per_point(2.0))
        .open();
    open(&mut window, NEWSLETTER);
    let before = placed(&outside);

    // A real window keeps its size when the zoom changes, so it is fewer
    // points of egui wide. The harness has to be told.
    window.ctx.set_zoom_factor(1.25);
    window.set_size(egui::vec2(WIDTH, HEIGHT) / 1.25);
    window.run();
    let zoomed = placed(&outside);
    assert_eq!(zoomed.rect.max, egui::pos2(WIDTH, HEIGHT));
    assert_eq!(zoomed.rect.top(), before.rect.top() * 1.25);
    assert_eq!(zoomed.scale, 2.0);
}

/// The window with something of egui on top.
struct Covered {
    window: MailWindow,
    cover: Rc<Cell<Cover>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Cover {
    Nothing,
    Modal,
    PopupAt(egui::Pos2),
}

impl eframe::App for Covered {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.window.logic(ctx, frame);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        match self.cover.get() {
            Cover::Nothing => {}
            Cover::Modal => {
                egui::Modal::new(egui::Id::unique("modal")).show(&ctx, |ui| ui.label("Sure?"));
            }
            Cover::PopupAt(at) => {
                egui::Popup::new(egui::Id::unique("popup"), ctx, at, ui.layer_id())
                    .show(|ui| ui.label("Menu"));
            }
        }
        self.window.ui(ui, frame);
    }
}

#[test]
fn a_popup_or_modal_over_the_page_hides_it_without_a_reload() {
    let outside = Outside::default();
    let cover = Rc::new(Cell::new(Cover::Nothing));
    let (shell, shared) = (outside.shell(), Rc::clone(&cover));
    let mut window = Harness::builder()
        .with_size([WIDTH, HEIGHT])
        .build_eframe(|cc| Covered {
            window: MailWindow::new(cc, shell),
            cover: shared,
        });
    let mail = window.get_by_label_contains(NEWSLETTER);
    mail.click();
    window.run();
    let area = placed(&outside);

    let over_the_page = area.rect.center();
    for over in [Cover::Modal, Cover::PopupAt(over_the_page)] {
        cover.set(over);
        window.run();
        assert_eq!(outside.take_calls(), [Call::Hide]);
        window.run_steps(3);
        assert_eq!(outside.take_calls(), []);

        // One frame has to be enough: nothing asks for a second one.
        cover.set(Cover::Nothing);
        window.step();
        assert_eq!(outside.take_calls(), [Call::Place(area)]);
    }

    // A menu that ends above the page leaves it alone.
    cover.set(Cover::PopupAt(egui::pos2(10.0, 2.0)));
    window.run();
    assert_eq!(outside.take_calls(), []);
}

#[test]
fn a_page_that_had_the_keyboard_gets_it_back_with_its_place() {
    let outside = Outside::default();
    let cover = Rc::new(Cell::new(Cover::Nothing));
    let (shell, shared) = (outside.shell(), Rc::clone(&cover));
    let mut window = Harness::builder()
        .with_size([WIDTH, HEIGHT])
        .build_eframe(|cc| Covered {
            window: MailWindow::new(cc, shell),
            cover: shared,
        });
    window.get_by_label_contains(NEWSLETTER).focus();
    window.run();
    window.key_press(egui::Key::Enter);
    window.run();
    let calls = outside.take_calls();
    let [Call::Load(_), Call::Place(area), Call::Focus] = calls[..] else {
        panic!("{calls:?}");
    };

    cover.set(Cover::PopupAt(area.rect.center()));
    window.run();
    assert_eq!(outside.take_calls(), [Call::Hide]);
    cover.set(Cover::Nothing);
    window.run();
    assert_eq!(outside.take_calls(), [Call::Place(area), Call::Focus]);
}

#[test]
fn a_followed_link_reaches_the_system_only_escaped_and_with_an_allowed_scheme() {
    let (mut window, outside) = setup(PHONE).open();
    open(&mut window, NEWSLETTER);
    for link in [
        "https://example.com/oferta?id=7",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "MAILTO:ogrod@example.com",
        "tel:+48 22 123",
        "mailto:Jan <jan@example.com>",
    ] {
        outside.follow(link);
    }
    window.run();
    assert_eq!(
        outside.take_opened(),
        [
            "https://example.com/oferta?id=7",
            "MAILTO:ogrod@example.com",
            "tel:+48%2022%20123",
            "mailto:Jan%20%3Cjan@example.com%3E",
        ]
    );
    assert_eq!(outside.take_effects(), [], "links are not for the model");
}
