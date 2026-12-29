//! Linux has no web view that fits under winit: WebKitGTK needs a GTK window,
//! and as a child view it knows only X11. The thread shows its plain text.

use crate::WebView;
use std::path::Path;

pub fn open(_: &eframe::CreationContext<'_>, _: &Path) -> Option<Box<dyn WebView>> {
    None
}

pub fn open_url(ctx: &egui::Context, url: &str) {
    ctx.open_url(egui::OpenUrl::new_tab(url));
}
