//! Paints the screens into picture files, to look at them without a device.
//!
//!     cargo run -p mail-app --example screenshots -- <folder>
//!
//! It writes `ui-phone-<screen>.png` and `ui-wide-<screen>.png`. The threads show
//! their text: the web view with their page belongs to the system, and nothing
//! can paint it here.

#[path = "../tests/support/mod.rs"]
mod support;

use egui::{Key, pos2};
use egui_kittest::kittest::Queryable as _;
use mail_app_core::{Event, Mailbox, demo_mailbox, models};
use std::path::{Path, PathBuf};
use support::*;

/// What a model could have written about the first mails of the demo.
const SUMMARIES: [&str; 3] = [
    "Spotkanie zespołu zostało przeniesione na czwartek o 14:00 z powodu warsztatów z klientem. \
     Piotr potwierdził udział i dopisze punkt o wdrożeniu modułu płatności.",
    "Piotr poprawił ponawianie płatności i dodał testy. Prosi o ponowne sprawdzenie zmian.",
    "Zamówienie zostało wysłane i dotrze kurierem w ciągu dwóch dni.",
];

struct Studio {
    folder: PathBuf,
    kind: &'static str,
    size: [f32; 2],
    scale: f32,
}

fn main() {
    let folder = std::env::args_os()
        .nth(1)
        .expect("a folder for the pictures");
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder).expect("the folder");
    for (kind, size, scale) in [("phone", PHONE, 3.0), ("wide", DESKTOP, 2.0)] {
        let folder = folder.to_owned();
        let studio = Studio {
            folder,
            kind,
            size,
            scale,
        };
        studio.inbox();
        studio.threads();
        studio.model();
        studio.summaries();
    }
}

impl Studio {
    fn open(&self, mailbox: Mailbox) -> (Window, Outside) {
        setup(self.size)
            .with_mailbox(mailbox)
            .without_web_view()
            .configure(|builder| {
                builder
                    .with_pixels_per_point(self.scale)
                    .with_render_cursor(false)
            })
            .open()
    }

    fn take(&self, window: &mut Window, name: &str) {
        let file = self.folder.join(format!("ui-{}-{name}.png", self.kind));
        let picture = window.render().expect("a picture");
        picture.save(&file).expect("a file");
        println!("{}", file.display());
    }

    fn inbox(&self) {
        let (mut window, _) = self.open(demo_mailbox(&clock()));
        self.take(&mut window, "list");
        window.hover_at(line(&window, "Code review").rect().center());
        window.run();
        self.take(&mut window, "list-hovered");
        window.remove_cursor();
        for _ in 0..2 {
            key(&mut window, Key::ArrowDown);
        }
        self.take(&mut window, "list-focused");
        key(&mut window, Key::Enter);
        self.take(&mut window, "thread-focused");
        key(&mut window, Key::Escape);

        let bundle = "Kurier Przykładowy, 2,";
        scroll_to(&mut window, bundle);
        open(&mut window, bundle);
        window.remove_cursor();
        window.run();
        self.take(&mut window, "bundle");
    }

    fn threads(&self) {
        for (name, subject) in [
            ("thread", "Plan sprintu i podział zadań"),
            ("thread-newsletter", "Zimowy przegląd ogrodu"),
            ("thread-emoji", "Zdjęcia z Mazur"),
        ] {
            let (mut window, _) = self.open(demo_mailbox(&clock()));
            scroll_to(&mut window, subject);
            open(&mut window, subject);
            window.remove_cursor();
            window.run();
            self.take(&mut window, name);
        }
    }

    fn model(&self) {
        let (mut window, outside) = self.open(demo_mailbox(&clock()));
        select_tab(&mut window, "Summary");
        window.remove_cursor();
        window.run_steps(2);
        self.take(&mut window, "summary-waiting");

        outside.report(Event::ModelChecked { installed: false });
        window.run();
        self.take(&mut window, "summary-no-model");

        window.get_by_label_contains("Pobierz").click();
        let total = models::DEFAULT_MODEL.bytes;
        let done = total / 100 * 42;
        window.run();
        outside.report(Event::DownloadProgress { done, total });
        window.remove_cursor();
        window.run();
        self.take(&mut window, "summary-downloading");

        let error = "Brak połączenia z internetem. Sprawdź sieć i spróbuj ponownie.";
        outside.report(Event::DownloadFinished(Err(error.into())));
        window.run();
        self.take(&mut window, "summary-download-error");
    }

    fn summaries(&self) {
        let (mut window, outside) = self.open(demo_mailbox(&clock()));
        outside.report(Event::ModelChecked { installed: true });
        window.run();
        select_tab(&mut window, "Summary");
        window.remove_cursor();
        for (number, summary) in SUMMARIES.iter().enumerate() {
            let job = outside.take_job();
            let result = Ok(summary.to_string());
            outside.report(Event::SummaryFinished { job, result });
            window.run_steps(3);
            if number == 1 {
                self.take(&mut window, "summary-summarizing");
            }
        }
        let job = outside.take_job();
        let result = Err("Model zwrócił pustą odpowiedź".to_owned());
        outside.report(Event::SummaryFinished { job, result });
        window.run_steps(3);
        window.get_by_label("Retry").scroll_to_me();
        window.run_steps(3);
        self.take(&mut window, "summary-error");

        for _ in 5..=9 {
            let job = outside.take_job();
            let result = Ok(SUMMARIES[1].to_owned());
            outside.report(Event::SummaryFinished { job, result });
            window.run_steps(3);
        }
        window.hover_at(pos2(200.0, 400.0));
        window.get_by_label_contains("● Aktywny").scroll_to_me();
        window.remove_cursor();
        window.run();
        self.take(&mut window, "summary-done");
        window.get_by_label_contains("● Aktywny").click_secondary();
        window.remove_cursor();
        window.run();
        self.take(&mut window, "delete-dialog");

        let mut read = demo_mailbox(&clock());
        read.threads.iter_mut().for_each(|it| it.is_read = true);
        let (mut window, outside) = self.open(read);
        outside.report(Event::ModelChecked { installed: true });
        window.run();
        select_tab(&mut window, "Summary");
        window.remove_cursor();
        window.run();
        self.take(&mut window, "summary-nothing");
    }
}
