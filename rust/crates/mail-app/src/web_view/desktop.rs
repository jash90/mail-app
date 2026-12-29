//! The system web view of macOS and Windows, a child of the window made by wry.

#[cfg(target_os = "macos")]
use super::macos as platform;
#[cfg(target_os = "windows")]
use super::windows as platform;
use crate::{WebArea, WebView};
use egui::FocusDirection;
use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{NewWindowResponse, PermissionResponse, WebContext, WebViewBuilder};

/// A page that kills its process at once is not loaded for ever.
const REST_AFTER_REVIVAL: Duration = Duration::from_secs(10);

/// What the engine reports between two frames.
pub struct Reports {
    ctx: egui::Context,
    /// Loads of our own that the engine still has to ask about.
    own_loads: Cell<u32>,
    links: RefCell<Vec<String>>,
    page_lost: Cell<bool>,
    exit: Cell<Option<FocusDirection>>,
    #[cfg(target_os = "macos")]
    key_handed_on: Cell<bool>,
}

impl Reports {
    /// Whether the engine may go there. It asks about everything, so whatever
    /// is not our own page is a link the user followed.
    fn allows(&self, url: &str) -> bool {
        // WebKit calls a page given as text `about:blank`, WebView2 may call
        // it by its `data:` form. Nobody but us loads one, except for Reload
        // in the menu of the page, which would leave it empty.
        if url == "about:blank" || url.starts_with("data:") {
            let own = self.own_loads.get();
            self.own_loads.set(own.saturating_sub(1));
            return own > 0;
        }
        // A jump within the page.
        if url.starts_with("about:blank#") {
            return true;
        }
        self.follow(url.to_owned());
        false
    }

    fn follow(&self, url: String) {
        self.links.borrow_mut().push(url);
        self.ctx.request_repaint();
    }

    fn lose_page(&self) {
        self.page_lost.set(true);
        self.ctx.request_repaint();
    }

    /// Tab led out of the page.
    pub fn walk_out(&self, direction: FocusDirection) {
        self.exit.set(Some(direction));
        self.ctx.request_repaint();
    }

    /// A click gave the page the keyboard. egui does not see it, and one of its
    /// controls would go on to look as if it had it.
    #[cfg(target_os = "macos")]
    pub fn walk_in(&self) {
        self.ctx.memory_mut(|memory| {
            if let Some(control) = memory.focused() {
                memory.surrender_focus(control);
            }
        });
        self.ctx.request_repaint();
    }

    /// The page had no use for a key and gave it to egui, and the keyboard with it.
    #[cfg(target_os = "macos")]
    pub fn hand_on_key(&self) {
        self.key_handed_on.set(true);
        self.ctx.request_repaint();
    }
}

struct Desktop {
    view: wry::WebView,
    page: String,
    is_visible: bool,
    reports: Rc<Reports>,
    revived_at: Option<Instant>,
    #[cfg(target_os = "macos")]
    _events: platform::EventMonitor,
    /// wry wants it to outlive the view, so it stands after it.
    _context: WebContext,
}

/// Creates the web view in the window, hidden.
pub fn open(cc: &eframe::CreationContext<'_>, data_dir: &Path) -> Option<Box<dyn WebView>> {
    if !platform::shows_pages() {
        log::warn!("the web view of this system is too old, mails show as text");
        return None;
    }
    match Desktop::new(cc, data_dir) {
        Ok(desktop) => Some(Box::new(desktop)),
        Err(error) => {
            log::warn!("no web view, mails show as text: {error}");
            None
        }
    }
}

impl Desktop {
    fn new(cc: &eframe::CreationContext<'_>, data_dir: &Path) -> wry::Result<Desktop> {
        let reports = Rc::new(Reports {
            ctx: cc.egui_ctx.clone(),
            own_loads: Cell::new(0),
            links: RefCell::default(),
            page_lost: Cell::new(false),
            exit: Cell::new(None),
            #[cfg(target_os = "macos")]
            key_handed_on: Cell::new(false),
        });
        // Only Windows uses the folder. Without one it writes beside the program.
        let mut context = WebContext::new(Some(data_dir.join("web-view")));
        let (navigation, new_window) = (Rc::clone(&reports), Rc::clone(&reports));
        let process = Rc::clone(&reports);
        let builder = WebViewBuilder::new_with_web_context(&mut context)
            .with_visible(false)
            .with_focused(false)
            .with_background_color((0, 0, 0, 255))
            .with_javascript_disabled()
            .with_incognito(true)
            .with_autoplay(false)
            .with_permission_handler(|_| PermissionResponse::Deny)
            .with_download_started_handler(|_, _| false)
            .with_navigation_handler(move |url| navigation.allows(&url))
            .with_new_window_req_handler(move |url, _| {
                new_window.follow(url);
                NewWindowResponse::Deny
            });
        #[cfg(target_os = "macos")]
        let builder = platform::configure(builder, move || process.lose_page())?;
        // Never `build`: it replaces the view of winit, which then panics.
        let view = builder.build_as_child(cc)?;
        #[cfg(target_os = "windows")]
        platform::on_lost_page(&view, move || process.lose_page())?;
        #[cfg(target_os = "windows")]
        platform::on_exit(&view, Rc::clone(&reports))?;
        Ok(Desktop {
            #[cfg(target_os = "macos")]
            _events: platform::attach(&view, &reports)?,
            view,
            page: String::new(),
            is_visible: false,
            reports,
            revived_at: None,
            _context: context,
        })
    }

    fn load_page(&self) {
        self.reports.own_loads.update(|loads| loads + 1);
        report(self.view.load_html(&self.page));
    }

    /// The process of a page can die, for example when memory runs out.
    fn revive_page(&mut self) {
        let is_too_soon = self
            .revived_at
            .is_some_and(|at| at.elapsed() < REST_AFTER_REVIVAL);
        if self.page.is_empty() || is_too_soon {
            return;
        }
        self.revived_at = Some(Instant::now());
        self.load_page();
    }
}

impl WebView for Desktop {
    fn load(&mut self, page: &str) {
        page.clone_into(&mut self.page);
        self.load_page();
    }

    fn place(&mut self, area: Option<WebArea>) {
        if let Some(area) = area {
            report(self.view.set_bounds(bounds(area)));
        } else {
            // A hidden view would keep the keyboard.
            report(self.view.focus_parent());
        }
        if self.is_visible != area.is_some() {
            self.is_visible = area.is_some();
            report(self.view.set_visible(self.is_visible));
        }
    }

    fn focus(&mut self) {
        report(self.view.focus());
    }

    fn unfocus(&mut self) {
        report(self.view.focus_parent());
    }

    fn take_exit(&mut self) -> Option<FocusDirection> {
        let exit = self.reports.exit.take()?;
        self.unfocus();
        Some(exit)
    }

    fn take_links(&mut self) -> Vec<String> {
        if self.reports.page_lost.take() {
            self.revive_page();
        }
        // The key has reached egui by now
        #[cfg(target_os = "macos")]
        if self.reports.key_handed_on.take() && self.is_visible {
            report(self.view.focus());
        }
        // On Windows a click beside the page leaves the keyboard in it.
        #[cfg(target_os = "windows")]
        if self.reports.ctx.input(|input| input.pointer.any_pressed()) {
            report(self.view.focus_parent());
        }
        self.reports.links.take()
    }
}

/// wry rounds to whole points on macOS. The top goes down to the next one, so
/// that the page never covers the line above it.
fn bounds(area: WebArea) -> wry::Rect {
    let min = area.rect.min.ceil();
    let size = area.rect.max - min;
    wry::Rect {
        position: LogicalPosition::new(min.x, min.y).into(),
        size: LogicalSize::new(size.x, size.y).into(),
    }
}

fn report(result: wry::Result<()>) {
    if let Err(error) = result {
        log::warn!("web view: {error}");
    }
}
