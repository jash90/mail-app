//! Runs eframe until the activity is destroyed.
//!
//! winit 0.30 does not tell the app about that, and eframe's own loop would go
//! on for ever. GameActivity blocks the UI thread until `android_main` has
//! returned, so the next start of the app would find a frozen process.
//!
//! winit also makes one event loop per process and no other after it. That is
//! why `MainActivity` ends the process when it is destroyed.

use crate::activity;
use android_activity::AndroidApp;
use eframe::{AppCreator, EframeWinitApplication, NativeOptions, UserEvent};
use mail_app::signals;
use std::sync::atomic::{AtomicBool, Ordering};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::platform::android::EventLoopBuilderExtAndroid as _;
use winit::window::WindowId;

static IS_CLOSING: AtomicBool = AtomicBool::new(false);

/// Ends the loop with its next event. GameActivity sends one when it is destroyed.
pub fn close() {
    IS_CLOSING.store(true, Ordering::Release);
}

pub fn run(app: AndroidApp, options: NativeOptions, creator: AppCreator<'_>) -> eframe::Result {
    let event_loop = EventLoop::with_user_event()
        .with_android_app(app.clone())
        .build()?;
    let window = eframe::create_native("Mail", options, creator, &event_loop);
    event_loop.run_app(&mut UntilClosed {
        window,
        app,
        keeps_screen_on: false,
    })?;
    Ok(())
}

struct UntilClosed<'app> {
    window: EframeWinitApplication<'app>,
    app: AndroidApp,
    keeps_screen_on: bool,
}

impl ApplicationHandler<UserEvent> for UntilClosed<'_> {
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.window.about_to_wait(event_loop);
        let is_working = signals::is_working();
        if self.keeps_screen_on != is_working {
            self.keeps_screen_on = is_working;
            activity::keep_screen_on(&self.app, is_working);
        }
        if IS_CLOSING.load(Ordering::Acquire) {
            event_loop.exit();
        }
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.window.new_events(event_loop, cause);
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.window.resumed(event_loop);
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.window.suspended(event_loop);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        self.window.user_event(event_loop, event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.window.window_event(event_loop, id, event);
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        self.window.device_event(event_loop, id, event);
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.window.memory_warning(event_loop);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.window.exiting(event_loop);
    }
}
