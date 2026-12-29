//! The start on Android: GameActivity calls `android_main` on a thread of its
//! own. The Java half, with the web view, is in `android/`.
#![cfg(target_os = "android")]

mod activity;
mod event_loop;
mod logcat;
mod web_view;

use android_activity::AndroidApp;
use eframe::egui_wgpu::WgpuSetup;
use eframe::wgpu::InstanceFlags;
use mail_app::{MailWindow, Shell};

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    logcat::init();
    let mut options = eframe::NativeOptions::default();
    if let WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        // The Vulkan driver of the emulator crashes when an object gets a name.
        setup.instance_descriptor.flags = InstanceFlags::DISCARD_HAL_LABELS;
    }
    let result = event_loop::run(
        app.clone(),
        options,
        Box::new(move |cc| {
            activity::connect(&cc.egui_ctx);
            let shell = Shell {
                data_dir: app.internal_data_path().unwrap_or_default(),
                web_view: web_view::open(&app),
                open_url: Box::new(move |url| activity::open_url(&app, url)),
            };
            Ok(Box::new(MailWindow::new(cc, shell)))
        }),
    );
    if let Err(error) = result {
        log::error!("the window closed: {error}");
    }
}
