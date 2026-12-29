//! The shared window: runs the screens and keeps the web view in step.

use crate::overlay::Overlay;
use crate::prototype::Screens;
use crate::{Shell, signals};
use egui::{Color32, UiBuilder};
use mail_kernel::links::is_allowed_link;

pub struct MailWindow {
    screens: Screens,
    overlay: Overlay,
    open_url: Box<dyn Fn(&str)>,
}

impl MailWindow {
    pub fn new(cc: &eframe::CreationContext<'_>, shell: Shell) -> MailWindow {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        signals::connect(&cc.egui_ctx);
        MailWindow {
            screens: Screens::new(),
            overlay: Overlay::new(shell.web_view),
            open_url: shell.open_url,
        }
    }
}

impl eframe::App for MailWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if signals::take_back() {
            self.screens.back();
        }

        // The colour of the page: it shows until the web view has painted.
        ui.painter().rect_filled(ui.max_rect(), 0.0, Color32::BLACK);
        let mut content = ui.new_child(UiBuilder::new().max_rect(ctx.content_rect()));
        let slot = self.screens.show(&mut content, self.overlay.shows_pages());
        signals::set_can_go_back(self.screens.can_go_back());

        self.overlay.update(&ctx, slot);
        for link in self.overlay.take_links() {
            if is_allowed_link(&link) {
                (self.open_url)(&link);
            }
        }
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        Color32::BLACK.to_normalized_gamma_f32()
    }
}
