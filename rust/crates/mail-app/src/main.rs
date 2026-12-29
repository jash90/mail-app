//! The start on the desktop, and on iOS, where the app is a program as well.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn main() -> eframe::Result {
    use mail_app::{MailWindow, Shell, web_view};

    const APP_ID: &str = "com.jash.mailapp.rust";
    const NAME: &str = "Mail";

    env_logger::init();
    let data_dir = dirs::data_local_dir().unwrap_or_default().join(APP_ID);
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id(APP_ID)
            .with_title(NAME)
            .with_icon(icon.expect("a picture"))
            .with_inner_size([1100.0, 760.0])
            .with_min_inner_size([360.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        NAME,
        options,
        Box::new(move |cc| {
            let ctx = cc.egui_ctx.clone();
            let shell = Shell {
                web_view: web_view::open(cc, &data_dir),
                open_url: Box::new(move |url| web_view::open_url(&ctx, url)),
                data_dir,
            };
            Ok(Box::new(MailWindow::new(cc, shell)))
        }),
    )
}

#[cfg(target_os = "ios")]
fn main() {
    mail_app::ios::run();
}

#[cfg(not(any(
    target_os = "ios",
    target_os = "linux",
    target_os = "macos",
    target_os = "windows"
)))]
fn main() {}
