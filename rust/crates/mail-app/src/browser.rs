//! The start in a browser. `web/app.js` calls [`start`] with the canvas and
//! with the few things that the window needs from the page around it.

use crate::{MailWindow, Shell, WebArea, WebView, signals};
use egui::{Event, FocusDirection, PointerButton};
use std::path::PathBuf;
use std::sync::Arc;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `host` in `web/app.js`.
    #[derive(Clone)]
    pub type Host;

    #[wasm_bindgen(method, js_name = loadMail)]
    fn load_mail(this: &Host, page: &str);

    /// In CSS pixels from the top left corner of the canvas.
    #[wasm_bindgen(method, js_name = placeMail)]
    fn place_mail(this: &Host, left: f32, top: f32, width: f32, height: f32);

    #[wasm_bindgen(method, js_name = hideMail)]
    fn hide_mail(this: &Host);

    #[wasm_bindgen(method, js_name = focusMail)]
    fn focus_mail(this: &Host);

    /// Positive is forward and negative back.
    #[wasm_bindgen(method, js_name = takeExit)]
    fn take_exit(this: &Host) -> i32;

    #[wasm_bindgen(method, js_name = setCanGoBack)]
    fn set_can_go_back(this: &Host, can_go_back: bool);
}

/// Returns once the window runs; its first frame follows at once. Without
/// `shows_pages` the browser is too old for the page of a thread, which is
/// built from declarative shadow trees, and mails show as text.
#[wasm_bindgen]
pub async fn start(
    canvas: web_sys::HtmlCanvasElement,
    host: Host,
    shows_pages: bool,
) -> Result<(), JsValue> {
    eframe::WebLogger::init(log::LevelFilter::Warn).ok();
    let options = eframe::WebOptions {
        should_prevent_default: Box::new(|event| !is_side_button(event)),
        ..Default::default()
    };
    eframe::WebRunner::new()
        .start(
            canvas,
            options,
            Box::new(move |cc| {
                let ctx = cc.egui_ctx.clone();
                let shell = Shell {
                    data_dir: PathBuf::new(),
                    web_view: shows_pages.then(|| Box::new(Frame(host.clone())) as _),
                    open_url: Box::new(move |url| ctx.open_url(egui::OpenUrl::new_tab(url))),
                };
                let window = MailWindow::new(cc, shell);
                cc.egui_ctx.on_end_pass(
                    "history of the browser",
                    Arc::new(move |_| host.set_can_go_back(signals::can_go_back())),
                );
                Ok(Box::new(window))
            }),
        )
        .await
}

/// The side buttons of a mouse go back and forward in the browser, as long as
/// egui does not claim them.
fn is_side_button(event: &Event) -> bool {
    matches!(
        event,
        Event::PointerButton {
            button: PointerButton::Extra1 | PointerButton::Extra2,
            ..
        }
    )
}

/// The browser's Back.
#[wasm_bindgen]
pub fn back() {
    signals::back();
}

/// The frame that shows a mail over the canvas.
struct Frame(Host);

impl WebView for Frame {
    fn load(&mut self, page: &str) {
        self.0.load_mail(page);
    }

    fn place(&mut self, area: Option<WebArea>) {
        match area {
            Some(WebArea { rect, .. }) => {
                self.0
                    .place_mail(rect.left(), rect.top(), rect.width(), rect.height());
            }
            None => self.0.hide_mail(),
        }
    }

    /// Tab leads through the links of the mail and then back to the canvas.
    fn focus(&mut self) {
        self.0.focus_mail();
    }

    fn take_exit(&mut self) -> Option<FocusDirection> {
        match self.0.take_exit() {
            1.. => Some(FocusDirection::Next),
            0 => None,
            ..0 => Some(FocusDirection::Previous),
        }
    }

    /// Links never come by here: the page opens them in a new tab.
    fn take_links(&mut self) -> Vec<String> {
        Vec::new()
    }
}
