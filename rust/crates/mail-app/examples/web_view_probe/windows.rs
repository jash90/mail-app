//! The checks for WebView2. They look at the page from outside: a server on
//! this computer sees which pictures it asks for, keys and clicks go through
//! the input of Windows, and the text comes back over the clipboard.
//!
//! Needs an unlocked desktop. The text on the clipboard is put back, other
//! contents are lost.

use eframe::wgpu::rwh::{HasWindowHandle as _, RawWindowHandle};
use mail_app::{WebArea, WebView, web_view};
use mail_kernel::html::{LinkTarget, PageMessage, thread_page};
use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HGLOBAL, HWND, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEINPUT, SendInput, VIRTUAL_KEY,
    VK_A, VK_C, VK_CONTROL, VK_ESCAPE, VK_OEM_PLUS, VK_TAB,
};
use windows::Win32::UI::WindowsAndMessaging::{SetCursorPos, SetForegroundWindow};

const HEADER: f32 = 56.0;
const PATIENCE: Duration = Duration::from_secs(60);
const UNICODE_TEXT: u32 = 13;

type Job = Box<dyn FnOnce(&mut Stage) + Send>;

struct Stage {
    view: Box<dyn WebView>,
    links: Vec<String>,
    /// Everything egui was told.
    told: Vec<egui::Event>,
    window: isize,
    jobs: Receiver<Job>,
}

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Web view probe",
        options,
        Box::new(|cc| {
            let RawWindowHandle::Win32(window) = cc.window_handle()?.as_raw() else {
                panic!("not a window of Windows");
            };
            let folder = std::env::temp_dir().join("web-view-probe");
            let (sender, jobs) = channel();
            let stage = Stage {
                view: web_view::open(cc, &folder).ok_or("no web view")?,
                links: Vec::new(),
                told: Vec::new(),
                window: window.hwnd.get(),
                jobs,
            };
            let remote = Remote {
                jobs: sender,
                ctx: cc.egui_ctx.clone(),
                asked: serve(),
            };
            let checks = std::thread::spawn(move || remote.check_all());
            // A panic counts as a failure and has to close the window as well.
            std::thread::spawn(move || std::process::exit(checks.join().unwrap_or(1)));
            Ok(Box::new(stage))
        }),
    )
}

impl eframe::App for Stage {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.links.append(&mut self.view.take_links());
        while let Ok(job) = self.jobs.try_recv() {
            job(self);
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        ui.label("Drawn by egui");
        self.told.extend(ui.input(|input| input.events.clone()));
    }
}

/// The paths that were asked for, each with its referrer.
type Asked = Arc<Mutex<Vec<(String, bool)>>>;

/// The side of the thread that runs the checks.
struct Remote {
    jobs: Sender<Job>,
    ctx: egui::Context,
    asked: (u16, Asked),
}

impl Remote {
    fn check_all(&self) -> i32 {
        let kept = clipboard_text();
        let mut failures = 0;
        let mut check = |what: &str, is_right: bool| {
            println!("{} {what}", if is_right { "ok    " } else { "FAILED" });
            failures += i32::from(!is_right);
        };
        let port = self.asked.0;
        let picture = |name: &str| format!("<img src='http://127.0.0.1:{port}/{name}'>");
        let mail = |html: &str| {
            let message = PageMessage {
                html,
                text: "",
                is_mine: false,
                is_newsletter: false,
                is_auto_reply: false,
                sent: "just now",
            };
            thread_page(&[message], LinkTarget::SameView)
        };
        let link =
            "<a style='display:block;height:300px' href='https://example.com/offer'>Zażółć</a>";

        self.show(mail(&format!("{link}{}", picture("small"))));
        check(
            "a mail is read, its shadow tree included",
            self.is_asked("small"),
        );
        check(
            "a picture does not say who asks",
            !self.has_referrer("small"),
        );

        self.click();
        let is_reported = self.wait(|stage| stage.links == ["https://example.com/offer"]);
        check("a click on a link is reported", is_reported);
        check(
            "the click took the keyboard into the page",
            self.wait(|stage| !stage.has_keyboard()),
        );

        press(&[VK_CONTROL, VK_A]);
        press(&[VK_CONTROL, VK_C]);
        let is_copied = wait(|| clipboard_text().contains("Zażółć"));
        println!("       on the clipboard: {:?}", clipboard_text());
        check("Ctrl+A and Ctrl+C copy the mail", is_copied);
        check(
            "and leave the keyboard there",
            self.run(|stage| !stage.has_keyboard()),
        );

        press(&[VK_ESCAPE]);
        check(
            "Escape in the page reaches egui once",
            self.is_told(egui::Key::Escape, false),
        );
        check(
            "and takes the keyboard along",
            self.wait(|stage| stage.has_keyboard()),
        );

        send(&[key(&VK_ESCAPE, Default::default())]);
        self.click();
        self.wait(|stage| !stage.has_keyboard());
        send(&[key(&VK_ESCAPE, KEYEVENTF_KEYUP)]);
        std::thread::sleep(Duration::from_secs(1));
        check(
            "a key let go in the page leaves the keyboard there",
            self.run(|stage| !stage.has_keyboard()),
        );

        press(&[VK_CONTROL, VK_OEM_PLUS]);
        let is_zoom = self.is_told(egui::Key::Plus, true) || self.is_told(egui::Key::Equals, true);
        check("Ctrl+Plus reaches egui with Ctrl", is_zoom);

        self.click();
        self.wait(|stage| !stage.has_keyboard());
        for _ in 0..4 {
            press(&[VK_TAB]);
        }
        check(
            "Tab leads out of the page",
            self.wait(|stage| stage.has_keyboard()),
        );

        let text = "<p>żółw</p>".repeat(300_000);
        self.show(mail(&format!("{text}{}", picture("large"))));
        check("a page of 4 MB is read to its end", self.is_asked("large"));

        self.show(mail(&format!("{link}{}", picture("again"))));
        check("a page to lose", self.is_asked("again"));
        let browser = children(std::process::id());
        println!("       children of this program: {browser:?}");
        check("a browser belongs to this program", !browser.is_empty());
        browser.iter().flat_map(|it| children(*it)).for_each(kill);
        check(
            "the page is back after its process died",
            self.is_asked("again"),
        );

        // The web view rests between two revivals
        std::thread::sleep(Duration::from_secs(11));
        browser.into_iter().for_each(kill);
        check(
            "the page is back after the browser died",
            self.is_asked("again"),
        );
        self.run(|stage| stage.links.clear());
        self.click();
        check(
            "and its links work",
            self.wait(|stage| stage.links.len() == 1),
        );

        children(std::process::id()).into_iter().for_each(kill);
        check(
            "a browser that dies at once again is given up",
            self.wait(|stage| stage.view.is_lost()),
        );

        // Also one that is still starting
        let is_given_up = wait(|| {
            children(std::process::id()).into_iter().for_each(kill);
            self.run(|stage| stage.view.is_lost())
        });
        check("a browser that keeps dying is given up", is_given_up);

        set_clipboard_text(&kept);
        println!("{failures} failed");
        failures.min(1)
    }

    /// Runs a job on the main thread and waits for its answer.
    fn run<T: Send + 'static>(&self, job: impl FnOnce(&mut Stage) -> T + Send + 'static) -> T {
        let (answer, answers) = channel();
        let job = Box::new(move |stage: &mut Stage| answer.send(job(stage)).expect("a listener"));
        self.jobs.send(job).expect("the window is open");
        self.ctx.request_repaint();
        answers.recv_timeout(PATIENCE).expect("the window answers")
    }

    fn wait(&self, done: impl Fn(&mut Stage) -> bool + Copy + Send + 'static) -> bool {
        wait(|| self.run(done))
    }

    fn show(&self, page: String) {
        self.run(move |stage| {
            stage.view.load(&page);
            let area = egui::Rect::from_min_max(egui::pos2(0.0, HEADER), egui::pos2(520.0, 640.0));
            stage.view.place(Some(WebArea {
                rect: area,
                scale: 1.0,
            }));
        });
    }

    /// Whether the page asks for a picture, from now on or since the last look.
    fn is_asked(&self, name: &str) -> bool {
        let path = format!("/{name}");
        let is_asked = wait(|| {
            self.asked
                .1
                .lock()
                .unwrap()
                .iter()
                .any(|(it, _)| *it == path)
        });
        self.asked
            .1
            .lock()
            .unwrap()
            .retain(|(it, has_referrer)| *it != path || *has_referrer);
        is_asked
    }

    fn has_referrer(&self, name: &str) -> bool {
        let asked = self.asked.1.lock().unwrap();
        asked
            .iter()
            .any(|(path, has_referrer)| path.ends_with(name) && *has_referrer)
    }

    /// Whether egui was told of exactly one press of a key.
    fn is_told(&self, wanted: egui::Key, has_ctrl: bool) -> bool {
        let presses = move |stage: &mut Stage| {
            let is_wanted = |event: &&egui::Event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => *key == wanted && modifiers.ctrl == has_ctrl,
                _ => false,
            };
            stage.told.iter().filter(is_wanted).count()
        };
        let is_told = wait(|| self.run(presses) > 0);
        is_told && self.run(presses) == 1
    }

    /// Clicks into the page, on the link if it begins with one.
    fn click(&self) {
        let window = self.run(|stage| stage.window);
        let mut at = POINT { x: 200, y: 200 };
        // SAFETY: the window is open, and the point is valid for the call.
        unsafe {
            let window = HWND(window as _);
            let _ = SetForegroundWindow(window);
            let _ = ClientToScreen(window, &mut at);
            let _ = SetCursorPos(at.x, at.y);
        }
        let button = |flags| INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dwFlags: flags,
                    ..Default::default()
                },
            },
        };
        send(&[button(MOUSEEVENTF_LEFTDOWN), button(MOUSEEVENTF_LEFTUP)]);
        std::thread::sleep(Duration::from_millis(300));
    }
}

impl Stage {
    /// Whether the window of winit has the keyboard, not the page in it.
    fn has_keyboard(&self) -> bool {
        // SAFETY: no conditions. This runs on the thread of the window.
        unsafe { GetFocus() }.0 as isize == self.window
    }
}

fn key(key: &VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    let ki = KEYBDINPUT {
        wVk: *key,
        dwFlags: flags,
        ..Default::default()
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki },
    }
}

/// Presses keys together and lets them go again.
fn press(keys: &[VIRTUAL_KEY]) {
    let down = keys.iter().map(|it| key(it, Default::default()));
    let up = keys.iter().rev().map(|it| key(it, KEYEVENTF_KEYUP));
    for input in down.chain(up) {
        send(&[input]);
        std::thread::sleep(Duration::from_millis(60));
    }
    std::thread::sleep(Duration::from_millis(200));
}

fn send(inputs: &[INPUT]) {
    // SAFETY: the inputs are complete, and the size is that of one.
    unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
}

/// Answers every request with an empty picture and writes down what it was for.
fn serve() -> (u16, Asked) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let port = listener.local_addr().expect("an address").port();
    let asked = Asked::default();
    let log = Arc::clone(&asked);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut request = vec![0; 8192];
            let length = stream.read(&mut request).unwrap_or(0);
            let request = String::from_utf8_lossy(&request[..length]).to_lowercase();
            if let Some(path) = request.split(' ').nth(1) {
                let has_referrer = request.contains("\nreferer:");
                log.lock().unwrap().push((path.to_owned(), has_referrer));
            }
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: image/svg+xml\r\nCache-Control: no-store\r\n\
                  Content-Length: 41\r\nConnection: close\r\n\r\n<svg xmlns='http://www.w3.org/2000/svg'/>",
            );
        }
    });
    (port, asked)
}

fn children(parent: u32) -> Vec<u32> {
    let mut found = Vec::new();
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: the entry carries its size, and the snapshot is closed once.
    unsafe {
        let snapshot =
            CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).expect("a list of processes");
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next.is_ok() {
            if entry.th32ParentProcessID == parent {
                found.push(entry.th32ProcessID);
            }
            next = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
    }
    found
}

fn kill(process: u32) {
    // SAFETY: only children of this program are passed, and the handle is closed once.
    unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_TERMINATE, false, process) {
            let _ = TerminateProcess(handle, 1);
            let _ = CloseHandle(handle);
        }
    }
}

fn clipboard_text() -> String {
    // SAFETY: the text is read while the clipboard is open, up to its zero.
    unsafe {
        if OpenClipboard(None).is_err() {
            return String::new();
        }
        let text = GetClipboardData(UNICODE_TEXT).map(|data| {
            let start = GlobalLock(HGLOBAL(data.0)).cast::<u16>();
            let text = windows::core::PCWSTR(start).to_string().unwrap_or_default();
            let _ = GlobalUnlock(HGLOBAL(data.0));
            text
        });
        let _ = CloseClipboard();
        text.unwrap_or_default()
    }
}

fn set_clipboard_text(text: &str) {
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: the memory has room for the text, and the clipboard takes it over.
    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2) {
            let start = GlobalLock(memory).cast::<u16>();
            start.copy_from_nonoverlapping(text.as_ptr(), text.len());
            let _ = GlobalUnlock(memory);
            let _ = SetClipboardData(UNICODE_TEXT, Some(HANDLE(memory.0)));
        }
        let _ = CloseClipboard();
    }
}

fn wait(done: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}
