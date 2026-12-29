//! Keeps the web view where the screens want it.

use crate::{WebArea, WebView};
use egui::emath::GuiRounding as _;
use egui::{Order, Rect};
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
}

pub struct Overlay {
    web_view: Option<Box<dyn WebView>>,
    page: Option<Page>,
    area: Option<WebArea>,
}

impl Overlay {
    pub fn new(web_view: Option<Box<dyn WebView>>) -> Overlay {
        Overlay {
            web_view,
            page: None,
            area: None,
        }
    }

    /// If not, the screens show the text of a mail themselves.
    pub fn shows_pages(&self) -> bool {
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
        self.page = page;
        self.area = area;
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
