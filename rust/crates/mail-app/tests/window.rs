//! What the window asks of a web view, seen by one that writes the calls down.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use mail_app::{MailWindow, Shell, WebArea, WebView};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
enum Call {
    Load(String),
    Place(WebArea),
    Hide,
}

/// Everything the window does to the outside.
#[derive(Clone, Default)]
struct Outside {
    calls: Rc<RefCell<Vec<Call>>>,
    links: Rc<RefCell<Vec<String>>>,
    opened: Rc<RefCell<Vec<String>>>,
}

impl WebView for Outside {
    fn load(&mut self, page: &str) {
        self.calls.borrow_mut().push(Call::Load(page.to_owned()));
    }
    fn place(&mut self, area: Option<WebArea>) {
        let call = area.map_or(Call::Hide, Call::Place);
        self.calls.borrow_mut().push(call);
    }
    fn take_links(&mut self) -> Vec<String> {
        self.links.take()
    }
}

impl Outside {
    fn shell(&self) -> Shell {
        let opened = Rc::clone(&self.opened);
        Shell {
            data_dir: PathBuf::new(),
            web_view: Some(Box::new(self.clone())),
            open_url: Box::new(move |url| opened.borrow_mut().push(url.to_owned())),
        }
    }

    fn take_calls(&self) -> Vec<Call> {
        self.calls.take()
    }
}

const WIDTH: f32 = 400.0;
const HEIGHT: f32 = 700.0;

fn window(outside: &Outside) -> Harness<'static, MailWindow> {
    let shell = outside.shell();
    Harness::builder()
        .with_size([WIDTH, HEIGHT])
        .with_pixels_per_point(2.0)
        .build_eframe(|cc| MailWindow::new(cc, shell))
}

fn open<State>(harness: &mut Harness<'_, State>, subject: &str) {
    harness.get_by_label(subject).click();
    harness.run();
}

/// The only call since the last look, which has to be about the place.
fn moved_to(outside: &Outside) -> WebArea {
    match &outside.take_calls()[..] {
        [Call::Place(area)] => *area,
        other => panic!("expected one new place, got {other:?}"),
    }
}

#[test]
fn a_page_is_loaded_once_and_placed_below_the_header() {
    let outside = Outside::default();
    let mut harness = window(&outside);
    harness.run();
    assert_eq!(outside.take_calls(), [], "the list needs no web view");

    open(&mut harness, "Newsletter");
    let calls = outside.take_calls();
    let [Call::Load(page), Call::Place(area)] = &calls[..] else {
        panic!("{calls:?}");
    };
    assert!(page.contains("Zimowy przegląd ogrodu"));
    assert_eq!(area.scale, 2.0);
    let header = harness.get_by_label("Close").rect();
    assert!(area.rect.top() >= header.bottom());
    assert!(area.rect.top() <= header.bottom() + 24.0);
    assert_eq!(area.rect.x_range(), egui::Rangef::new(0.0, WIDTH));
    assert_eq!(area.rect.bottom(), HEIGHT);

    harness.hover_at(area.rect.center());
    harness.run_steps(5);
    assert_eq!(outside.take_calls(), [], "nothing changed");
}

#[test]
fn closing_hides_the_page_and_leaves_nothing_of_it() {
    let outside = Outside::default();
    let mut harness = window(&outside);
    open(&mut harness, "Hostile");
    outside.take_calls();

    open(&mut harness, "Close");
    assert_eq!(
        outside.take_calls(),
        [Call::Hide, Call::Load(String::new())]
    );
    harness.run_steps(3);
    assert_eq!(outside.take_calls(), []);

    open(&mut harness, "Hostile");
    assert!(matches!(
        &outside.take_calls()[..],
        [Call::Load(_), Call::Place(_)]
    ));
}

#[test]
fn the_page_holds_all_messages_of_the_thread_in_order() {
    let outside = Outside::default();
    let mut harness = window(&outside);
    open(&mut harness, "All in one thread");
    let calls = outside.take_calls();
    let Call::Load(page) = &calls[0] else {
        panic!("{calls:?}");
    };
    let at = |text| page.find(text).expect(text);
    assert!(at("Zimowy przegląd ogrodu") < at("Hostile message"));
    assert!(at("Hostile message") < at("<pre>"));
}

#[test]
fn the_page_follows_the_size_and_the_safe_area() {
    let outside = Outside::default();
    let mut harness = window(&outside);
    open(&mut harness, "Newsletter");
    let Some(Call::Place(before)) = outside.take_calls().pop() else {
        panic!("not placed");
    };

    harness.set_size([600.0, 500.0].into());
    harness.run();
    let resized = moved_to(&outside);
    assert_eq!(resized.rect.max, egui::pos2(600.0, 500.0));
    assert_eq!(resized.rect.min, before.rect.min);

    let bars = egui::Margin {
        left: 10,
        right: 20,
        top: 40,
        bottom: 30,
    };
    harness.input_mut().safe_area_insets = Some(egui::SafeAreaInsets(bars.into()));
    harness.run();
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
    let outside = Outside::default();
    let mut harness = window(&outside);
    open(&mut harness, "Newsletter");
    let Some(Call::Place(before)) = outside.take_calls().pop() else {
        panic!("not placed");
    };

    // A real window keeps its size when the zoom changes, so it is fewer
    // points of egui wide. The harness has to be told.
    harness.ctx.set_zoom_factor(1.25);
    harness.set_size(egui::vec2(WIDTH, HEIGHT) / 1.25);
    harness.run();
    let Some(Call::Place(zoomed)) = outside.take_calls().pop() else {
        panic!("the header grew, so the page has to move");
    };
    assert_eq!(zoomed.rect.max, egui::pos2(WIDTH, HEIGHT));
    assert_eq!(zoomed.rect.top(), before.rect.top() * 1.25);
    assert_eq!(zoomed.scale, 2.0);
}

/// The window with something of egui on top, which its own screens lack.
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
    let mut harness = Harness::builder()
        .with_size([WIDTH, HEIGHT])
        .build_eframe(|cc| Covered {
            window: MailWindow::new(cc, shell),
            cover: shared,
        });
    open(&mut harness, "Newsletter");
    let Some(Call::Place(area)) = outside.take_calls().pop() else {
        panic!("not placed");
    };

    let over_the_page = area.rect.center();
    for over in [Cover::Modal, Cover::PopupAt(over_the_page)] {
        cover.set(over);
        harness.run();
        assert_eq!(outside.take_calls(), [Call::Hide]);
        harness.run_steps(3);
        assert_eq!(outside.take_calls(), []);

        // One frame has to be enough: nothing asks for a second one.
        cover.set(Cover::Nothing);
        harness.step();
        assert_eq!(outside.take_calls(), [Call::Place(area)]);
    }

    // A menu that ends above the page leaves it alone.
    cover.set(Cover::PopupAt(egui::pos2(10.0, 2.0)));
    harness.run();
    assert_eq!(outside.take_calls(), []);
}

#[test]
fn a_followed_link_reaches_the_system_only_with_an_allowed_scheme() {
    let outside = Outside::default();
    let mut harness = window(&outside);
    open(&mut harness, "Newsletter");
    outside.links.borrow_mut().extend(
        [
            "https://example.com/oferta?id=7",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "MAILTO:ogrod@example.com",
        ]
        .map(String::from),
    );
    harness.run();
    assert_eq!(
        outside.opened.take(),
        [
            "https://example.com/oferta?id=7",
            "MAILTO:ogrod@example.com"
        ]
    );
}

#[test]
fn without_a_web_view_the_thread_shows_its_text() {
    let shell = Shell {
        web_view: None,
        ..Outside::default().shell()
    };
    let mut harness = Harness::builder()
        .with_size([WIDTH, HEIGHT])
        .build_eframe(|cc| MailWindow::new(cc, shell));
    open(&mut harness, "Plain text");
    harness.get_by_label_contains("1 < 2");
}
