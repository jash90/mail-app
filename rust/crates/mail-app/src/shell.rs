//! What a platform gives to the shared window.

use egui::FocusDirection;
use std::path::PathBuf;

pub struct Shell {
    /// The private folder of the app, for models. Empty in the browser.
    pub data_dir: PathBuf,
    /// Without one the thread shows its plain text.
    pub web_view: Option<Box<dyn WebView>>,
    /// Hands a link to the system. Only called with links that
    /// `is_allowed_link` accepts.
    pub open_url: Box<dyn Fn(&str)>,
}

/// A system web view laid over the window. It scrolls itself and covers what
/// egui paints below it. One exists for the life of the window.
///
/// Every call comes from the thread that draws. A page is loaded before it is
/// placed, and neither call repeats while nothing changes. When the thread
/// closes, an empty text is loaded, so that a mail never shows for a moment
/// where the next one is about to appear. The view itself has to be black.
pub trait WebView {
    /// Replaces the page, with scripts off. When the engine loses the page
    /// later (its process died), the web view loads it again by itself.
    fn load(&mut self, page: &str);

    /// Shows the page there. `None` hides it and gives the keyboard to egui.
    fn place(&mut self, area: Option<WebArea>);

    /// Gives the keyboard to the page that is shown, so that it can be read
    /// without a pointer. Called when the page is placed, never for a hidden
    /// one. `place(None)` gives the keyboard back. Phones have none to give.
    ///
    /// The page then keeps the keyboard, but keys that it has no use for, Escape
    /// above all, should still reach egui.
    fn focus(&mut self) {}

    /// Hands the page the last key that egui got in its place. Called right
    /// after `focus`. Without it that key only moves the keyboard, and the user
    /// has to press it again to scroll.
    fn repeat_key(&mut self) {}

    /// Gives the keyboard back to egui while the page stays in sight.
    fn unfocus(&mut self) {}

    /// Which way the user left the page with Tab since the last call: past its
    /// last link (`Next`) or before its first (`Previous`). The keyboard is with
    /// egui again by then, and a repaint is requested. A platform that cannot
    /// tell says nothing, and it takes one more Tab to go on from there.
    fn take_exit(&mut self) -> Option<FocusDirection> {
        None
    }

    /// The links the user followed, asked for in every frame. The navigation
    /// itself is cancelled, and a new link has to request a repaint.
    fn take_links(&mut self) -> Vec<String>;

    /// Whether the engine is gone for good. The thread then shows its text.
    fn is_lost(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WebArea {
    /// Logical points of the platform, origin top left, with egui's zoom
    /// factor already in it. Times `scale` the edges are whole pixels, but for
    /// the error of the floats: round them.
    pub rect: egui::Rect,
    /// Native pixels per point.
    pub scale: f32,
}
