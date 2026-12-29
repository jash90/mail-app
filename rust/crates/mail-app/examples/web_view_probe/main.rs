//! Checks the web view of macOS or Windows in a real window: what it shows, who
//! gets the wheel, the keys and the links, and that a page survives its process.
//! The tests with a fake web view cannot tell.
//!
//!     cargo run -p mail-app --example web_view_probe -- [<folder for pictures>] [--pointer]
//!
//! It takes the keyboard while it runs, and with `--pointer` the pointer too. On
//! Windows it always takes both and makes no pictures. No other window may lie
//! over its own meanwhile.

#[cfg(target_os = "macos")]
mod checks;
#[cfg(target_os = "macos")]
mod stage;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Web view probe",
        options,
        Box::new(|cc| {
            let (stage, remote) = stage::Stage::new(cc);
            let checks = std::thread::spawn(move || checks::run(&remote));
            // A panic counts as a failure and has to close the window as well.
            std::thread::spawn(move || std::process::exit(checks.join().unwrap_or(1)));
            Ok(Box::new(stage))
        }),
    )
}

#[cfg(target_os = "windows")]
fn main() -> eframe::Result {
    windows::run()
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn main() {}
