//! Keeps the web view where the screens want it.

use crate::{WebArea, WebView};
use egui::emath::GuiRounding as _;
use egui::{FocusDirection, Order, Rect};
use mail_kernel::html::{LinkTarget, PageMessage, thread_page};
use std::rc::Rc;

/// In a browser a link has to leave the frame that holds the page.
const LINKS: LinkTarget = if cfg!(target_arch = "wasm32") {
    LinkTarget::NewTab
} else {
    LinkTarget::SameView
};

/// The page of an open thread. A screen builds it once and keeps it: another
/// page is loaded again, which loses the place the user has read up to.
#[derive(Clone)]
pub struct Page(Rc<str>);

impl Page {
    pub fn new(messages: &[PageMessage<'_>]) -> Page {
        Page(thread_page(messages, LINKS).into())
    }
}

/// What a screen asks for in every frame in which it shows a page.
pub struct Slot {
    pub page: Page,
    /// In points of egui.
    pub rect: Rect,
    /// The keyboard is meant for the page.
    pub has_keyboard: bool,
    /// egui got a key that was meant for the page, so it is not there.
    pub missed_key: bool,
}

pub struct Overlay {
    web_view: Option<Box<dyn WebView>>,
    page: Option<Page>,
    area: Option<WebArea>,
    has_keyboard: bool,
    /// The user walked out of the page with Tab, and egui goes on in this frame.
    is_left: bool,
}

impl Overlay {
    pub fn new(web_view: Option<Box<dyn WebView>>) -> Overlay {
        Overlay {
            web_view,
            page: None,
            area: None,
            has_keyboard: false,
            is_left: false,
        }
    }

    /// If not, the screens show the text of a mail themselves.
    pub fn shows_pages(&mut self) -> bool {
        let _ = self.web_view.take_if(|web_view| web_view.is_lost());
        self.web_view.is_some()
    }

    /// Follows the screens. Belongs at the end of a frame, when it is known
    /// what egui drew over the page.
    pub fn update(&mut self, ctx: &egui::Context, slot: Option<Slot>) {
        let Some(web_view) = &mut self.web_view else {
            return;
        };
        // egui lays this frame out once more, and only that counts.
        if ctx.will_discard() {
            return;
        }
        let area = slot
            .as_ref()
            .filter(|slot| slot.rect.is_positive() && !is_covered(ctx, slot.rect))
            .map(|slot| web_area(ctx, slot.rect));
        let is_meant = slot.as_ref().is_some_and(|slot| slot.has_keyboard);
        let missed_key = slot.as_ref().is_some_and(|slot| slot.missed_key);
        let has_keyboard = is_meant && area.is_some() && !self.is_left;
        let page = slot.map(|slot| slot.page);

        if area.is_none() && self.area.is_some() {
            web_view.place(None);
        }
        if !is_same(page.as_ref(), self.page.as_ref()) {
            web_view.load(page.as_ref().map_or("", |page| &page.0));
        }
        if area.is_some() && area != self.area {
            web_view.place(area);
        }
        if has_keyboard && (missed_key || !self.has_keyboard) {
            web_view.focus();
            if missed_key {
                web_view.repeat_key();
            }
        }
        // A screen reader gave it to a control
        let is_taken = !is_meant && ctx.memory(|memory| memory.focused().is_some());
        if is_taken && self.has_keyboard && area.is_some() {
            web_view.unfocus();
        }
        self.page = page;
        self.area = area;
        self.has_keyboard = has_keyboard;
    }

    /// Which way the user walked out of the page with Tab. Asked for in every frame.
    pub fn take_exit(&mut self) -> Option<FocusDirection> {
        let exit = self.web_view.as_mut()?.take_exit();
        self.is_left = exit.is_some();
        exit
    }

    pub fn take_links(&mut self) -> Vec<String> {
        self.web_view
            .as_mut()
            .map_or_else(Vec::new, |web_view| web_view.take_links())
    }
}

fn is_same(a: Option<&Page>, b: Option<&Page>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Rc::ptr_eq(&a.0, &b.0),
        (None, None) => true,
        _ => false,
    }
}

/// egui's points grow with its zoom factor, those of the platform do not.
fn web_area(ctx: &egui::Context, rect: Rect) -> WebArea {
    WebArea {
        rect: rect.round_to_pixels(ctx.pixels_per_point()) * ctx.zoom_factor(),
        scale: ctx.native_pixels_per_point().unwrap_or(1.0),
    }
}

/// Whether a popup, a modal or a window of egui lies over the page. What was
/// painted in this pass tells it exactly. egui's own lists of open layers are
/// a frame old, and after a layer closes there may be no next frame.
fn is_covered(ctx: &egui::Context, rect: Rect) -> bool {
    let layers: Vec<_> = ctx.memory(|memory| {
        let above = |order| matches!(order, Order::Middle | Order::Foreground);
        memory
            .layer_ids()
            .filter(|layer| above(layer.order))
            .collect()
    });
    ctx.graphics(|graphics| {
        layers
            .iter()
            .filter_map(|layer| graphics.get(*layer))
            .flat_map(|painted| painted.all_entries())
            .any(|entry| {
                let visible = entry.shape.visual_bounding_rect();
                visible.intersect(entry.clip_rect).intersects(rect)
            })
    })
}
