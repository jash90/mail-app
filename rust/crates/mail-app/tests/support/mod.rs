//! A window that a test drives: with a model that answers what the test says, a
//! web view that writes down what is asked of it, and a time that stands still.

// Every test file uses another part of it
#![allow(dead_code)]

pub mod finger;

use egui::accesskit::Role;
use egui::{Color32, FocusDirection, Key, Shape};
use egui_kittest::kittest::{AccessKitNode, NodeT as _, Queryable as _};
use egui_kittest::{Harness, HarnessBuilder, Node};
use mail_app::worker::ModelWorker;
use mail_app::{MailWindow, Shell, WebArea, WebView};
use mail_app_core::{Effect, Event, Mailbox, demo_mailbox};
use mail_kernel::dates::{Clock, DateFormat};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

pub const PHONE: [f32; 2] = [393.0, 852.0];
/// Room for the whole demo list.
pub const TALL_PHONE: [f32; 2] = [393.0, 2700.0];
pub const DESKTOP: [f32; 2] = [1100.0, 760.0];

/// Monday, 28 December 2026, 08:20 in Warsaw: the moment the demo mailbox was
/// recorded for.
pub fn clock() -> Clock {
    Clock {
        now: "2026-12-28T07:20:00Z".parse().unwrap(),
        zone: jiff::tz::TimeZone::get("Europe/Warsaw").unwrap(),
        format: DateFormat::Pl,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    Load(String),
    Place(WebArea),
    Hide,
    Focus,
    RepeatKey,
    Unfocus,
}

/// Everything around the window.
#[derive(Clone, Default)]
pub struct Outside {
    /// What the window asked of the web view.
    calls: Rc<RefCell<Vec<Call>>>,
    /// Links the user is about to follow in the page.
    links: Rc<RefCell<Vec<String>>>,
    is_lost: Rc<Cell<bool>>,
    opened: Rc<RefCell<Vec<String>>>,
    effects: Rc<RefCell<Vec<Effect>>>,
    events: Rc<RefCell<Vec<Event>>>,
    exit: Rc<Cell<Option<FocusDirection>>>,
}

impl WebView for Outside {
    fn load(&mut self, page: &str) {
        self.calls.borrow_mut().push(Call::Load(page.to_owned()));
    }
    fn place(&mut self, area: Option<WebArea>) {
        let call = area.map_or(Call::Hide, Call::Place);
        self.calls.borrow_mut().push(call);
    }
    fn focus(&mut self) {
        self.calls.borrow_mut().push(Call::Focus);
    }
    fn repeat_key(&mut self) {
        self.calls.borrow_mut().push(Call::RepeatKey);
    }
    fn unfocus(&mut self) {
        self.calls.borrow_mut().push(Call::Unfocus);
    }
    fn take_exit(&mut self) -> Option<FocusDirection> {
        self.exit.take()
    }
    fn take_links(&mut self) -> Vec<String> {
        self.links.take()
    }
    fn is_lost(&self) -> bool {
        self.is_lost.get()
    }
}

impl ModelWorker for Outside {
    fn run(&mut self, effect: Effect) {
        self.effects.borrow_mut().push(effect);
    }
    fn take_events(&mut self) -> Vec<Event> {
        self.events.take()
    }
}

impl Outside {
    pub fn shell(&self) -> Shell {
        let opened = Rc::clone(&self.opened);
        Shell {
            data_dir: PathBuf::new(),
            web_view: Some(Box::new(self.clone())),
            open_url: Box::new(move |url| opened.borrow_mut().push(url.to_owned())),
        }
    }

    pub fn take_calls(&self) -> Vec<Call> {
        self.calls.take()
    }

    /// The pages that were loaded since the last look.
    pub fn take_pages(&self) -> Vec<String> {
        let calls = self.take_calls().into_iter();
        calls
            .filter_map(|call| match call {
                Call::Load(page) => Some(page),
                _ => None,
            })
            .collect()
    }

    pub fn follow(&self, link: &str) {
        self.links.borrow_mut().push(link.to_owned());
    }

    /// The engine of the web view is gone and does not come back.
    pub fn lose_web_view(&self) {
        self.is_lost.set(true);
    }

    pub fn take_opened(&self) -> Vec<String> {
        self.opened.take()
    }

    /// The user walks out of the page with Tab.
    pub fn leave_page(&self, direction: FocusDirection) {
        self.exit.set(Some(direction));
    }

    pub fn take_effects(&self) -> Vec<Effect> {
        self.effects.take()
    }

    /// The number of the only job that was started since the last look.
    pub fn take_job(&self) -> u64 {
        match self.take_effects()[..] {
            [Effect::Summarize { job, .. }] => job,
            ref other => panic!("one job expected, got {other:?}"),
        }
    }

    pub fn report(&self, event: Event) {
        self.events.borrow_mut().push(event);
    }
}

pub type Window = Harness<'static, MailWindow>;

pub struct Setup {
    size: [f32; 2],
    mailbox: Mailbox,
    has_web_view: bool,
    builder: HarnessBuilder<MailWindow>,
}

/// The demo mailbox in a window of this size.
pub fn setup(size: [f32; 2]) -> Setup {
    Setup {
        size,
        mailbox: demo_mailbox(&clock()),
        has_web_view: true,
        // A few frames more than a click needs
        builder: Harness::builder().with_max_steps(10),
    }
}

impl Setup {
    pub fn with_mailbox(self, mailbox: Mailbox) -> Setup {
        Setup { mailbox, ..self }
    }

    pub fn without_web_view(self) -> Setup {
        Setup {
            has_web_view: false,
            ..self
        }
    }

    pub fn configure(
        self,
        change: impl FnOnce(HarnessBuilder<MailWindow>) -> HarnessBuilder<MailWindow>,
    ) -> Setup {
        Setup {
            builder: change(self.builder),
            ..self
        }
    }

    pub fn open(self) -> (Window, Outside) {
        let outside = Outside::default();
        let mut shell = outside.shell();
        if !self.has_web_view {
            shell.web_view = None;
        }
        let worker = Box::new(outside.clone());
        let mut harness = self.builder.with_size(self.size).build_eframe(|cc| {
            MailWindow::with_parts(cc, shell, self.mailbox, worker, Box::new(clock))
        });
        harness.run();
        assert_eq!(outside.take_effects(), [Effect::CheckModel]);
        (harness, outside)
    }
}

/// Opens a tab, by its name.
pub fn select_tab(window: &mut Window, name: &str) {
    window.get_by_role_and_label(Role::Tab, name).click();
    window.run_steps(4);
}

/// The line of a mail or a bundle, by a part of its name.
pub fn line<'a>(window: &'a Window, part: &'a str) -> Node<'a> {
    window.get_by(move |node| is_line(node) && name(node).contains(part))
}

pub fn find_line<'a>(window: &'a Window, part: &'a str) -> Option<Node<'a>> {
    window.query_by(move |node| is_line(node) && name(node).contains(part))
}

/// A line names its sender, its subject and its time.
fn is_line(node: &AccessKitNode<'_>) -> bool {
    node.role() == Role::Button && name(node).rsplit(", ").next().is_some_and(is_time)
}

fn is_time(text: &str) -> bool {
    let digits = text.as_bytes();
    digits.len() == 5 && digits[2] == b':' && digits[..2].iter().all(u8::is_ascii_digit)
}

pub fn name(node: &AccessKitNode<'_>) -> String {
    node.label().unwrap_or_default()
}

/// What the list shows, from top to bottom: day headings as `# Today`.
pub fn list(window: &Window) -> Vec<String> {
    let nodes = window.query_all_by(|node| {
        let is_day = node.role() == Role::Heading && node.level() == Some(3);
        is_day || is_line(node)
    });
    let mut rows: Vec<_> = nodes
        .map(|node| {
            let text = name(&node.accesskit_node());
            let is_day = node.accesskit_node().role() == Role::Heading;
            let row = if is_day { format!("# {text}") } else { text };
            (node.rect().top(), row)
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, row)| row).collect()
}

/// Moves the wheel over the list, down for a positive distance.
pub fn scroll(window: &mut Window, points: f32) {
    window.hover_at(egui::pos2(100.0, 400.0));
    window.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -points),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    });
    window.run_steps(20);
}

/// Scrolls down until a line stands in the middle of the list.
pub fn scroll_to(window: &mut Window, part: &str) {
    for _ in 0..100 {
        let top = find_line(window, part).map(|it| it.rect().top());
        match top {
            Some(..450.0) => return,
            _ => scroll(window, 100.0),
        }
    }
    panic!("no line with {part}");
}

/// Opens a mail by a part of the name of its line.
pub fn open(window: &mut Window, part: &str) {
    line(window, part).click();
    window.run();
}

pub fn press(window: &mut Window, button: &str) {
    window.get_by_role_and_label(Role::Button, button).click();
    window.run_steps(4);
}

/// Presses a key and waits until the window is still.
pub fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

/// The name of the control that has the keyboard.
pub fn focused(window: &Window) -> Option<String> {
    let mut nodes = window.query_all_by(|node| node.is_focused() && node.role() != Role::Window);
    nodes.next().map(|node| name(&node.accesskit_node()))
}

/// The names of the lines of the demo mailbox, from top to bottom.
pub fn demo_lines() -> Vec<String> {
    let (window, _) = setup(TALL_PHONE).open();
    let mut lines = list(&window);
    lines.retain(|line| !line.starts_with('#'));
    lines
}

/// The demo mailbox without unread mail.
pub fn read_mailbox() -> Mailbox {
    let mut mailbox = demo_mailbox(&clock());
    for thread in &mut mailbox.threads {
        thread.is_read = true;
    }
    mailbox
}

/// The Summary tab with nine summaries, or nine errors.
pub fn finish_summaries(window: &mut Window, outside: &Outside, result: Result<&str, &str>) {
    outside.report(Event::ModelChecked { installed: true });
    window.run();
    select_tab(window, "Summary");
    for _ in 0..9 {
        let job = outside.take_job();
        let result = result.map(str::to_owned).map_err(str::to_owned);
        outside.report(Event::SummaryFinished { job, result });
        window.run_steps(3);
    }
    assert_eq!(outside.take_effects(), [Effect::ReleaseModel]);
    window.run();
}

/// The rings around the control with the keyboard: rectangles with a line of
/// two points and no colour of their own.
pub fn rings(window: &Window) -> Vec<egui::Rect> {
    let shapes = window.output().shapes.iter();
    shapes
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.stroke.width == 2.0 && rect.fill == Color32::TRANSPARENT => {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect()
}

/// Everything that is written in the window, buttons and headings included.
pub fn has_text(window: &Window, text: &str) -> bool {
    painted(window).iter().any(|it| it.text == text)
}

/// A text as it was painted.
pub struct Painted {
    pub text: String,
    pub color: Color32,
    /// Of the font: 400 is normal, 700 bold.
    pub weight: f32,
    pub rect: egui::Rect,
}

/// The texts of the last frame, as far as they can be seen.
pub fn painted(window: &Window) -> Vec<Painted> {
    let shapes = window.output().shapes.iter();
    shapes
        .filter_map(|clipped| {
            let Shape::Text(text) = &clipped.shape else {
                return None;
            };
            let rect = text.galley.rect.translate(text.pos.to_vec2());
            let format = &text.galley.job.sections.first()?.format;
            let weight = format.coords.as_ref().last();
            clipped.clip_rect.intersects(rect).then(|| Painted {
                text: text.galley.text().to_owned(),
                color: format.color,
                weight: weight.map_or(400.0, |(_, value)| *value),
                rect,
            })
        })
        .collect()
}
