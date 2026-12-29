//! The start on iOS, called by `main.rs`, and the Rust side of `ios/Scene.m`.
//! All of it but the log runs on the main thread, where winit runs eframe. The
//! program links only with that file, so it is built by `ios/build-sim.sh`.

mod emoji;

use crate::{MailWindow, Shell, WebArea, WebView, signals};
use eframe::egui_wgpu::WgpuSetup;
use std::ffi::{CStr, OsStr, c_char};
use std::os::unix::ffi::OsStrExt as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

static CONTEXT: OnceLock<egui::Context> = OnceLock::new();
static LINKS: Mutex<Vec<String>> = Mutex::new(Vec::new());

// `ios/Scene.m` implements these. A text is a pointer and its length in bytes.
unsafe extern "C" {
    fn mail_data_dir() -> *const c_char;
    fn mail_insets(sides: *mut [f32; 4]);
    fn mail_log(text: *const u8, length: usize);
    fn mail_open_url(url: *const u8, length: usize);
    fn mail_page_hide();
    fn mail_page_load(html: *const u8, length: usize);
    fn mail_page_open();
    fn mail_page_place(x: f64, y: f64, width: f64, height: f64);
}

pub fn run() {
    start_log();
    let options = eframe::NativeOptions {
        wgpu_options: gpu_options(),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Mail",
        options,
        Box::new(|cc| {
            let _ = CONTEXT.set(cc.egui_ctx.clone());
            cc.egui_ctx.add_plugin(Insets);
            cc.egui_ctx.add_glyph_rasterizer(emoji::rasterizer());
            let shell = Shell {
                data_dir: data_dir(),
                web_view: Some(Box::new(Page::open())),
                open_url: Box::new(open_url),
            };
            Ok(Box::new(MailWindow::new(cc, shell)))
        }),
    );
    if let Err(error) = result {
        log::error!("{error}");
    }
}

/// Metal in the simulator passes on 15 variables between the shader stages,
/// one less than eframe asks for. egui itself uses two.
fn gpu_options() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut options = eframe::egui_wgpu::WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup {
        let describe = Arc::clone(&setup.device_descriptor);
        setup.device_descriptor = Arc::new(move |adapter| {
            let mut device = describe(adapter);
            let wanted = &mut device.required_limits.max_inter_stage_shader_variables;
            *wanted = (*wanted).min(adapter.limits().max_inter_stage_shader_variables);
            device
        });
    }
    options
}

fn data_dir() -> PathBuf {
    // SAFETY: the main thread, and `Scene.m` keeps the path.
    let path = unsafe { CStr::from_ptr(mail_data_dir()) };
    PathBuf::from(OsStr::from_bytes(path.to_bytes()))
}

fn open_url(url: &str) {
    // SAFETY: the main thread, and the text outlives the call.
    unsafe { mail_open_url(url.as_ptr(), url.len()) };
}

/// Tells egui which part of the screen is free. egui-winit asks the window for
/// it, which `Scene.m` makes answer that nothing is covered.
struct Insets;

impl egui::Plugin for Insets {
    fn debug_name(&self) -> &'static str {
        "iOS insets"
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        let mut sides = [0.0; 4];
        // SAFETY: the main thread, and the array outlives the call.
        unsafe { mail_insets(&raw mut sides) };
        let [top, left, bottom, right] = sides.map(|side| side / ctx.zoom_factor());
        input.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 {
            left,
            right,
            top,
            bottom,
        }));
    }
}

/// The `WKWebView` that `Scene.m` lays over the window. There is only one.
struct Page;

impl Page {
    fn open() -> Page {
        // SAFETY: the main thread, and the window exists.
        unsafe { mail_page_open() };
        Page
    }
}

impl WebView for Page {
    fn load(&mut self, page: &str) {
        // SAFETY: the main thread, and the text outlives the call.
        unsafe { mail_page_load(page.as_ptr(), page.len()) };
    }

    fn place(&mut self, area: Option<WebArea>) {
        let Some(WebArea { rect, scale }) = area else {
            // SAFETY: the main thread.
            unsafe { mail_page_hide() };
            return;
        };
        let snap = |points: f32| f64::from((points * scale).round()) / f64::from(scale);
        let (left, top) = (snap(rect.left()), snap(rect.top()));
        let (right, bottom) = (snap(rect.right()), snap(rect.bottom()));
        // SAFETY: the main thread.
        unsafe { mail_page_place(left, top, right - left, bottom - top) };
    }

    fn take_links(&mut self) -> Vec<String> {
        std::mem::take(&mut LINKS.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// UIKit changed something that the next frame has to follow.
#[unsafe(no_mangle)]
extern "C" fn mail_repaint() {
    if let Some(ctx) = CONTEXT.get() {
        ctx.request_repaint();
    }
}

#[unsafe(no_mangle)]
extern "C" fn mail_wants_frame() -> bool {
    CONTEXT
        .get()
        .is_some_and(egui::Context::has_requested_repaint)
}

#[unsafe(no_mangle)]
extern "C" fn mail_can_go_back() -> bool {
    signals::can_go_back()
}

#[unsafe(no_mangle)]
extern "C" fn mail_back() {
    signals::back();
}

/// The user followed a link in the page.
///
/// # Safety
/// `url` is a text that ends with a zero.
#[unsafe(no_mangle)]
unsafe extern "C" fn mail_link(url: *const c_char) {
    // SAFETY: the caller keeps the promise above.
    let url = unsafe { CStr::from_ptr(url) };
    LINKS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(url.to_string_lossy().into_owned());
    mail_repaint();
}

fn start_log() {
    struct Log;

    impl log::Log for Log {
        fn enabled(&self, _: &log::Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &log::Record<'_>) {
            let text = format!("{} {}: {}", record.level(), record.target(), record.args());
            // SAFETY: the system log takes text from any thread, and this one
            // outlives the call.
            unsafe { mail_log(text.as_ptr(), text.len()) };
        }

        fn flush(&self) {}
    }

    // Set through `SIMCTL_CHILD_RUST_LOG=debug xcrun simctl launch …`.
    let level = std::env::var("RUST_LOG")
        .ok()
        .and_then(|level| level.parse().ok());
    if log::set_logger(&Log).is_ok() {
        log::set_max_level(level.unwrap_or(log::LevelFilter::Warn));
    }
    // A crash of an app that no one started from a terminal leaves its reason
    // nowhere else.
    std::panic::set_hook(Box::new(|panic| log::error!("{panic}")));
}
