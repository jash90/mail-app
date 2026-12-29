//! A window with a line of egui above the web view, driven from another thread.

use block2::RcBlock;
use eframe::wgpu::rwh::{HasWindowHandle as _, RawWindowHandle};
use mail_app::{WebArea, WebView, web_view};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2_app_kit::{
    NSApplication, NSCursor, NSEvent, NSEventModifierFlags, NSEventType, NSPasteboard,
    NSPasteboardItem, NSPasteboardTypeString, NSView, NSWindow,
};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventTapLocation, CGEventType, CGMouseButton, CGScrollEventUnit,
};
use objc2_foundation::{NSArray, NSError, NSPoint, NSString};
use objc2_web_kit::WKWebView;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

pub const HEADER: f32 = 56.0;
const PATIENCE: Duration = Duration::from_secs(10);

/// Shorthands for the page of a thread. `evaluateJavaScript` works although
/// the page itself may not run scripts.
const PRELUDE: &str = "
    const boxes = [...document.querySelectorAll('.box')];
    const metas = [...document.querySelectorAll('.meta')];
    const mail = i => boxes[i].firstElementChild.shadowRoot.querySelector('.mail');
    const rect = e => e.getBoundingClientRect();
    const center = e => { const r = rect(e); return `${r.left + r.width / 2} ${r.top + r.height / 2}`; };";

type Job = Box<dyn FnOnce(&mut Stage) + Send>;

pub struct Stage {
    pub view: Box<dyn WebView>,
    pub links: Vec<String>,
    /// Where Tab led out of the page.
    pub exits: Vec<egui::FocusDirection>,
    /// A text field of egui, and everything egui was told.
    pub field: String,
    pub told: Vec<egui::Event>,
    /// The control of egui that has the keyboard.
    pub focused: Option<egui::Id>,
    pub window: Retained<NSWindow>,
    pub page: Retained<WKWebView>,
    jobs: Receiver<Job>,
}

/// The side of the thread that runs the checks.
pub struct Remote {
    jobs: Sender<Job>,
    ctx: egui::Context,
}

impl Stage {
    pub fn new(cc: &eframe::CreationContext<'_>) -> (Stage, Remote) {
        let view = web_view::open(cc, &std::env::temp_dir()).expect("a web view");
        let RawWindowHandle::AppKit(handle) = cc.window_handle().expect("a window").as_raw() else {
            panic!("not a window of AppKit");
        };
        // SAFETY: eframe gives the live view of its window.
        let below: &NSView = unsafe { handle.ns_view.cast().as_ref() };
        let page = below
            .subviews()
            .iter()
            .find_map(|view| view.downcast::<WKWebView>().ok())
            .expect("the web view is a child of the view of winit");
        let (sender, jobs) = channel();
        let stage = Stage {
            view,
            links: Vec::new(),
            exits: Vec::new(),
            field: String::new(),
            told: Vec::new(),
            focused: None,
            window: below.window().expect("a window"),
            page,
            jobs,
        };
        let remote = Remote {
            jobs: sender,
            ctx: cc.egui_ctx.clone(),
        };
        (stage, remote)
    }

    /// The area below the header.
    pub fn area(&self) -> WebArea {
        let size = self.window.contentLayoutRect().size;
        WebArea {
            rect: egui::Rect::from_min_max(
                egui::pos2(0.0, HEADER),
                egui::pos2(size.width as f32, size.height as f32),
            ),
            scale: self.window.backingScaleFactor() as f32,
        }
    }

    /// Whether the page has the keyboard.
    pub fn has_focus(&self) -> bool {
        self.window
            .firstResponder()
            .is_some_and(|view| std::ptr::addr_eq(&*view, &*self.page))
    }

    /// Whether the view of winit has it.
    pub fn egui_has_focus(&self) -> bool {
        // SAFETY: the view is alive.
        let below = unsafe { self.page.superview() };
        let first = self.window.firstResponder();
        first
            .zip(below)
            .is_some_and(|(first, below)| std::ptr::addr_eq(&*first, &*below))
    }

    /// From points below the title bar to the coordinates of the window.
    fn in_window(&self, [x, y]: [f64; 2]) -> NSPoint {
        NSPoint::new(x, self.window.contentLayoutRect().size.height - y)
    }

    fn post(&self, event: &NSEvent) {
        let mtm = MainThreadMarker::new().expect("the main thread");
        NSApplication::sharedApplication(mtm).postEvent_atStart(event, false);
    }

    fn mouse_event(&self, kind: NSEventType, at: [f64; 2]) -> Retained<NSEvent> {
        NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            kind, self.in_window(at), NSEventModifierFlags::empty(), 0.0,
            self.window.windowNumber(), None, 0, 1, 1.0,
        )
        .expect("a mouse event")
    }

    /// Moves the real pointer: nothing else enters the tracking area of the
    /// page, and WebKit asks where the pointer is before it sets a cursor.
    fn point(&self, at: [f64; 2]) {
        let on_screen = self.window.convertPointToScreen(self.in_window(at));
        let screen = self.window.screen().expect("a screen").frame().size.height;
        move_pointer(NSPoint::new(on_screen.x, screen - on_screen.y));
    }

    fn cursor(&self) -> &'static str {
        let cursor = NSCursor::currentCursor();
        let known = [
            ("arrow", NSCursor::arrowCursor()),
            ("IBeam", NSCursor::IBeamCursor()),
            ("pointingHand", NSCursor::pointingHandCursor()),
        ];
        known
            .iter()
            .find(|(_, known)| *known == cursor)
            .map_or("another", |(name, _)| name)
    }

    /// AppKit makes no wheel events, so this one starts out in Core Graphics,
    /// which has no public way to aim it at a window.
    fn wheel(&self, at: [f64; 2], delta: i32) {
        unsafe extern "C" {
            fn CGEventSetWindowLocation(event: &CGEvent, from_top_left: NSPoint);
        }
        const WINDOW_NUMBER: CGEventField = CGEventField(51);

        let event =
            CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Pixel, 1, delta, 0, 0)
                .expect("a wheel event");
        let number = self.window.windowNumber() as i64;
        CGEvent::set_integer_value_field(Some(&event), WINDOW_NUMBER, number);
        let from_top = self.window.frame().size.height - self.in_window(at).y;
        // SAFETY: the event is alive, and the function only stores the point.
        unsafe { CGEventSetWindowLocation(&event, NSPoint::new(at[0], from_top)) };
        self.post(&NSEvent::eventWithCGEvent(&event).expect("an event of AppKit"));
    }

    pub fn key(&self, characters: &str, code: u16, flags: NSEventModifierFlags) {
        let characters = NSString::from_str(characters);
        for kind in [NSEventType::KeyDown, NSEventType::KeyUp] {
            let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
                kind, NSPoint::ZERO, flags, 0.0, self.window.windowNumber(), None,
                &characters, &characters, false, code,
            );
            self.post(&event.expect("a key event"));
        }
    }
}

impl eframe::App for Stage {
    // Runs also while the window is hidden behind others.
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.links.append(&mut self.view.take_links());
        self.exits.extend(self.view.take_exit());
        while let Ok(job) = self.jobs.try_recv() {
            job(self);
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        ui.painter()
            .rect_filled(ui.max_rect(), 0.0, egui::Color32::BLACK);
        ui.horizontal(|ui| {
            ui.label("Drawn by egui");
            ui.text_edit_singleline(&mut self.field);
        });
        self.told.extend(ui.input(|input| input.events.clone()));
        self.focused = ui.memory(|memory| memory.focused());
    }
}

impl Remote {
    /// Runs a job on the main thread and waits for its answer.
    pub fn run<T: Send + 'static>(&self, job: impl FnOnce(&mut Stage) -> T + Send + 'static) -> T {
        let (answer, answers) = channel();
        let job = Box::new(move |stage: &mut Stage| answer.send(job(stage)).expect("a listener"));
        self.jobs.send(job).expect("the window is open");
        self.ctx.request_repaint();
        answers.recv_timeout(PATIENCE).expect("the window answers")
    }

    /// The value of an expression in the page.
    pub fn js(&self, expression: &str) -> String {
        let script = format!("(() => {{ {PRELUDE} return String({expression}); }})()");
        let (answer, answers) = channel();
        self.run(move |stage| {
            let answer = RcBlock::new(move |value: *mut AnyObject, error: *mut NSError| {
                // SAFETY: WebKit passes null or live objects.
                let (value, error) = unsafe { (value.as_ref(), error.as_ref()) };
                let text = value
                    .and_then(|value| value.downcast_ref::<NSString>())
                    .map_or_else(|| format!("{error:?}"), |text| text.to_string());
                let _ = answer.send(text);
            });
            let script = NSString::from_str(&script);
            // SAFETY: the block has the signature the method asks for.
            unsafe {
                stage
                    .page
                    .evaluateJavaScript_completionHandler(&script, Some(&answer));
            }
        });
        answers.recv_timeout(PATIENCE).expect("the page answers")
    }

    /// Waits until an expression in the page is true.
    pub fn wait_js(&self, expression: &str) -> bool {
        wait(|| self.js(expression) == "true")
    }

    /// Loads a page and shows it below the header.
    pub fn show(&self, page: String) {
        self.run(move |stage| {
            stage.view.load(&page);
            stage.view.place(Some(stage.area()));
        });
    }

    pub fn click(&self, at: [f64; 2]) {
        self.run(move |stage| {
            for kind in [NSEventType::LeftMouseDown, NSEventType::LeftMouseUp] {
                stage.post(&stage.mouse_event(kind, at));
            }
        });
    }

    pub fn wheel(&self, at: [f64; 2], delta: i32) {
        for _ in 0..10 {
            self.run(move |stage| stage.wheel(at, delta));
            pause(16);
        }
    }

    pub fn key(&self, characters: &'static str, code: u16, flags: NSEventModifierFlags) {
        self.run(move |stage| stage.key(characters, code, flags));
        pause(200);
    }

    /// The cursor after the pointer went there.
    pub fn cursor(&self, at: [f64; 2]) -> &'static str {
        // The page answers a move from outside of it only at the second one.
        for x in [at[0] - 1.0, at[0]] {
            self.run(move |stage| stage.point([x, at[1]]));
            pause(200);
        }
        self.run(|stage| stage.cursor())
    }

    /// The center of an element, in points below the title bar.
    pub fn center(&self, element: &str) -> [f64; 2] {
        let text = self.js(&format!("center({element})"));
        let mut parts = text.split(' ').map(|part| part.parse().expect("a number"));
        let mut next = || parts.next().expect("two numbers");
        [next(), next() + f64::from(HEADER)]
    }
}

pub fn pointer() -> NSPoint {
    CGEvent::location(CGEvent::new(None).as_deref())
}

pub fn move_pointer(to: NSPoint) {
    let event = CGEvent::new_mouse_event(None, CGEventType::MouseMoved, to, CGMouseButton::Left);
    CGEvent::post(CGEventTapLocation::HIDEventTap, event.as_deref());
}

/// What `copy` leaves on the clipboard, which afterwards holds what it held.
pub fn copied(copy: impl FnOnce()) -> String {
    let clipboard = NSPasteboard::generalPasteboard();
    let kept: Vec<_> = clipboard
        .pasteboardItems()
        .iter()
        .flat_map(|items| items.to_vec())
        .map(|item| {
            let copy = NSPasteboardItem::new();
            for kind in item.types() {
                if let Some(data) = item.dataForType(&kind) {
                    copy.setData_forType(&data, &kind);
                }
            }
            ProtocolObject::from_retained(copy)
        })
        .collect();
    clipboard.clearContents();
    copy();
    // SAFETY: a constant of AppKit.
    let text = || clipboard.stringForType(unsafe { NSPasteboardTypeString });
    // The page copies in another process.
    wait(|| text().is_some());
    let text = text();
    clipboard.clearContents();
    clipboard.writeObjects(&NSArray::from_retained_slice(&kept));
    text.map(|text| text.to_string()).unwrap_or_default()
}

pub fn wait(done: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        if done() {
            return true;
        }
        pause(50);
    }
    false
}

pub fn pause(milliseconds: u64) {
    std::thread::sleep(Duration::from_millis(milliseconds));
}
