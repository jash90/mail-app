//! The window of the app, the same on every platform. A platform opens it by
//! handing its [`Shell`] to a [`MailWindow`]: `main.rs` on the desktop, `ios`,
//! `browser`, and the crate `mail-android`.

#[cfg(target_os = "macos")]
mod awake;
mod clock;
mod icons;
mod overlay;
#[cfg(feature = "samples")]
mod samples;
mod shell;
pub mod signals;
mod theme;
mod views;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub mod web_view;
mod window;
pub mod worker;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_os = "ios")]
pub mod ios;

pub use shell::{Shell, WebArea, WebView};
pub use window::MailWindow;
