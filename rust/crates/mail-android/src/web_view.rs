//! The system web view, which the activity keeps above the surface of egui.

use crate::activity::{self, News};
use android_activity::AndroidApp;
use jni::objects::JString;
use mail_app::{WebArea, WebView};
use std::time::{Duration, Instant};

/// A page that kills its process at once is not loaded for ever.
const REST_AFTER_REVIVAL: Duration = Duration::from_secs(10);

/// In bytes. The engine takes a page as a `data:` link of up to 20 MiB, which
/// base64 and its escaped line breaks fill with 15.1 million bytes. Of a longer
/// page it shows nothing, and one of 25 MB runs the Java heap out of memory.
const LONGEST_PAGE: usize = 15_000_000;

struct Page {
    app: AndroidApp,
    html: String,
    revived_at: Option<Instant>,
}

/// Creates the web view, hidden. `None` if the one of this phone is too old.
pub fn open(app: &AndroidApp) -> Option<Box<dyn WebView>> {
    if !activity::call(app, |env, activity| activity.open_page(env)) {
        log::warn!("the web view is missing or too old, mails show as text");
        return None;
    }
    Some(Box::new(Page {
        app: app.clone(),
        html: String::new(),
        revived_at: None,
    }))
}

impl Page {
    fn load_page(&self) {
        activity::call(&self.app, |env, activity| {
            let html = JString::from_str(env, &self.html)?;
            activity.load_page(env, &html)
        });
    }

    /// The process of a page dies when memory runs out, mostly while the app
    /// is in the background. This runs with the first frame after that.
    fn revive_page(&mut self) {
        let is_too_soon = self
            .revived_at
            .is_some_and(|at| at.elapsed() < REST_AFTER_REVIVAL);
        if self.html.is_empty() || is_too_soon {
            return;
        }
        self.revived_at = Some(Instant::now());
        self.load_page();
    }
}

impl WebView for Page {
    fn load(&mut self, page: &str) {
        let end = page.floor_char_boundary(LONGEST_PAGE);
        if end < page.len() {
            log::warn!("a page of {} bytes is cut", page.len());
        }
        page[..end].clone_into(&mut self.html);
        self.load_page();
    }

    fn place(&mut self, area: Option<WebArea>) {
        activity::call(&self.app, |env, activity| {
            let Some(WebArea { rect, scale }) = area else {
                return activity.hide_page(env);
            };
            // The surface fills the parent of the web view, so both count
            // from the same corner.
            let [left, top, right, bottom] = [rect.left(), rect.top(), rect.right(), rect.bottom()]
                .map(|edge| (edge * scale).round() as i32);
            activity.place_page(env, left, top, right - left, bottom - top)
        });
    }

    fn take_links(&mut self) -> Vec<String> {
        let News {
            links,
            is_page_lost,
        } = activity::take_news();
        if is_page_lost {
            log::warn!("the process of the page died");
            self.revive_page();
        }
        links
    }
}
