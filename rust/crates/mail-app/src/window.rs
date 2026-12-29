//! The shared window: runs the app, its screens, its work and the web view.

use crate::overlay::Overlay;
use crate::views::{self, Screens};
use crate::worker::{self, ModelWorker};
use crate::{Shell, clock, signals, theme};
use egui::{Color32, UiBuilder};
use mail_app_core::{App, Effect, Intent, Mailbox, SummaryState, demo_mailbox, models};
use mail_kernel::dates::Clock;

pub struct MailWindow {
    app: App,
    screens: Screens,
    overlay: Overlay,
    /// `None` once the program ends.
    worker: Option<Box<dyn ModelWorker>>,
    open_url: Box<dyn Fn(&str)>,
    clock: Box<dyn Fn() -> Clock>,
    #[cfg(target_os = "macos")]
    awake: crate::awake::Awake,
}

impl MailWindow {
    pub fn new(cc: &eframe::CreationContext<'_>, shell: Shell) -> MailWindow {
        let worker = worker::start(&shell.data_dir, models::DEFAULT_MODEL, &cc.egui_ctx);
        let now = clock::system();
        let mailbox = demo_mailbox(&now);
        #[cfg(feature = "samples")]
        let mailbox = crate::samples::add_to(mailbox, &now);
        MailWindow::with_parts(cc, shell, mailbox, worker, Box::new(clock::system))
    }

    /// With mail, a model and a time that a test can choose.
    pub fn with_parts(
        cc: &eframe::CreationContext<'_>,
        shell: Shell,
        mailbox: Mailbox,
        worker: Box<dyn ModelWorker>,
        clock: Box<dyn Fn() -> Clock>,
    ) -> MailWindow {
        theme::apply(&cc.egui_ctx);
        views::configure(&cc.egui_ctx);
        signals::connect(&cc.egui_ctx);
        let (app, effects) = App::new(mailbox, models::DEFAULT_MODEL, &clock());
        let mut window = MailWindow {
            app,
            screens: Screens::default(),
            overlay: Overlay::new(shell.web_view),
            worker: Some(worker),
            open_url: shell.open_url,
            clock,
            #[cfg(target_os = "macos")]
            awake: crate::awake::Awake::default(),
        };
        window.run(effects);
        window
    }

    /// The order counts, see [`Effect`].
    fn run(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match (effect, &mut self.worker) {
                (Effect::OpenUrl(url), _) => (self.open_url)(&url),
                (effect, Some(worker)) => worker.run(effect),
                (_, None) => {}
            }
        }
    }

    fn handle(&mut self, intent: Intent, clock: &Clock) {
        let opens_thread = matches!(intent, Intent::OpenThread(_));
        let closes_thread = intent == Intent::CloseThread;
        let effects = self.app.handle(intent, clock);
        self.run(effects);
        if opens_thread {
            self.screens.thread_opened();
        }
        if closes_thread {
            self.screens.thread_closed();
        }
    }

    fn is_working(&self) -> bool {
        let mut summaries = self.app.summaries().items().iter();
        self.app.model().progress().is_some()
            || summaries.any(|it| it.state == SummaryState::Loading)
    }
}

impl eframe::App for MailWindow {
    /// The work goes on while the window is hidden.
    fn logic(&mut self, _: &egui::Context, _: &mut eframe::Frame) {
        let clock = (self.clock)();
        let events = self.worker.as_mut().map(|worker| worker.take_events());
        for event in events.into_iter().flatten() {
            let effects = self.app.receive(event, &clock);
            self.run(effects);
        }
        self.app.tick(&clock);
        let is_working = self.is_working();
        signals::set_is_working(is_working);
        #[cfg(target_os = "macos")]
        self.awake.follow(is_working);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let clock = (self.clock)();
        if signals::take_back()
            && let Some(intent) = self.screens.back(&self.app)
        {
            self.handle(intent, &clock);
        }
        if let Some(direction) = self.overlay.take_exit() {
            self.screens.mail_left(&ctx, direction);
        }

        // The colour of the page: it shows until the web view has painted
        ui.painter().rect_filled(ui.max_rect(), 0.0, Color32::BLACK);
        let mut content = ui.new_child(UiBuilder::new().max_rect(ctx.content_rect()));
        let links = self.overlay.take_links();
        let mut intents: Vec<_> = links.into_iter().map(Intent::OpenLink).collect();
        let shows_pages = self.overlay.shows_pages();
        let slot = self
            .screens
            .show(&mut content, &self.app, shows_pages, &mut intents);

        if !intents.is_empty() {
            // The next frame shows what they change
            ctx.request_repaint();
        }
        for intent in intents {
            self.handle(intent, &clock);
        }
        signals::set_can_go_back(self.screens.can_go_back(&self.app));
        self.overlay.update(&ctx, slot);
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        Color32::BLACK.to_normalized_gamma_f32()
    }

    /// The process may end before the window is dropped, and a model that is
    /// still writing then crashes it.
    #[cfg(not(target_arch = "wasm32"))]
    fn on_exit(&mut self) {
        self.worker = None;
    }
}
