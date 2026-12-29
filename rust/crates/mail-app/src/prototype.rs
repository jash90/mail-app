//! Stand-ins for the real screens: a list of four threads and one thread.

use crate::overlay::{Page, Slot};
use egui::{Align, Label, Layout, RichText, UiBuilder, vec2};
use mail_kernel::html::PageMessage;

const HEADER_HEIGHT: f32 = 56.0;

const NEWSLETTER: PageMessage<'static> = PageMessage {
    html: include_str!("../../../golden/extra/newsletter.html"),
    text: "Zimowy przegląd ogrodu",
    is_mine: false,
    is_newsletter: true,
    is_auto_reply: false,
    sent: "2d ago",
};
const HOSTILE: PageMessage<'static> = PageMessage {
    html: include_str!("../../../golden/extra/hostile.html"),
    text: "Hostile message",
    is_newsletter: false,
    sent: "3h ago",
    ..NEWSLETTER
};
const PLAIN_TEXT: PageMessage<'static> = PageMessage {
    html: "",
    text: "Cześć,\n\n1 < 2 & 3 > 2, a <b>to nie jest pogrubione</b>.\n\nPozdrawiam\nJan",
    is_mine: true,
    is_newsletter: false,
    sent: "Just now",
    ..NEWSLETTER
};

struct Thread {
    subject: &'static str,
    messages: &'static [PageMessage<'static>],
}

static THREADS: [Thread; 4] = [
    Thread {
        subject: "Newsletter",
        messages: &[NEWSLETTER],
    },
    Thread {
        subject: "Hostile",
        messages: &[HOSTILE],
    },
    Thread {
        subject: "Plain text",
        messages: &[PLAIN_TEXT],
    },
    Thread {
        subject: "All in one thread",
        messages: &[NEWSLETTER, HOSTILE, PLAIN_TEXT],
    },
];

/// The open thread, if there is one.
pub struct Screens(Option<(&'static Thread, Page)>);

impl Screens {
    pub fn new() -> Screens {
        Screens(None)
    }

    pub fn back(&mut self) {
        self.0 = None;
    }

    pub fn can_go_back(&self) -> bool {
        self.0.is_some()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, shows_pages: bool) -> Option<Slot> {
        let Some((thread, page)) = &self.0 else {
            self.0 = list(ui).map(|thread| (thread, Page::new(thread.messages)));
            return None;
        };
        let (header, body) = ui
            .max_rect()
            .split_top_bottom_at_y(ui.max_rect().top() + HEADER_HEIGHT);
        let is_closed = ui
            .scope_builder(
                UiBuilder::new()
                    .max_rect(header.shrink2(vec2(16.0, 8.0)))
                    .layout(Layout::right_to_left(Align::Center)),
                |ui| {
                    let close = ui.button("Close");
                    let subject = RichText::new(thread.subject).strong().size(20.0);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(Label::new(subject).truncate());
                    });
                    close.clicked()
                },
            )
            .inner;
        let slot = shows_pages.then(|| Slot {
            page: page.clone(),
            rect: body,
        });
        if !shows_pages {
            ui.scope_builder(UiBuilder::new().max_rect(body.shrink(16.0)), |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for message in thread.messages {
                        ui.label(message.text);
                        ui.small(message.sent);
                    }
                });
            });
        }
        if is_closed || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.0 = None;
            return None;
        }
        slot
    }
}

fn list(ui: &mut egui::Ui) -> Option<&'static Thread> {
    let rect = ui.max_rect().shrink(16.0);
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.spacing_mut().item_spacing.y = 12.0;
        ui.heading("Inbox");
        let mut chosen = None;
        for thread in &THREADS {
            let button = egui::Button::new(thread.subject).min_size(vec2(200.0, 44.0));
            if ui.add(button).clicked() {
                chosen = Some(thread);
            }
        }
        chosen
    })
    .inner
}
