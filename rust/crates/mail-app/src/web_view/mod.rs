//! The web view of the desktop, and the way out for the links in it.

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod desktop;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub use desktop::open;
#[cfg(target_os = "linux")]
pub use linux::{open, open_url};
#[cfg(target_os = "macos")]
pub use macos::open_url;
#[cfg(target_os = "windows")]
pub use windows::open_url;
