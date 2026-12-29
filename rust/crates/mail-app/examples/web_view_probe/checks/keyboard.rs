//! Who gets the keys, and how the keyboard goes into the page and out of it.

use super::{Checks, NEWSLETTER, page};
use crate::stage::{Remote, copied, pause, wait};
use egui::{FocusDirection, Key, Modifiers};
use objc2_app_kit::NSEventModifierFlags;

const NO_KEYS: NSEventModifierFlags = NSEventModifierFlags::empty();
const COMMAND: NSEventModifierFlags = NSEventModifierFlags::Command;
const SHIFT: NSEventModifierFlags = NSEventModifierFlags::Shift;
/// The text field in the header.
const FIELD: [f64; 2] = [200.0, 10.0];

fn has_focus(remote: &Remote) -> bool {
    remote.run(|stage| stage.has_focus())
}

/// The keys that egui heard since the last look, with what was held.
fn heard(remote: &Remote) -> Vec<(Key, Modifiers)> {
    remote.run(|stage| {
        let events = std::mem::take(&mut stage.told).into_iter();
        let keys = events.filter_map(|event| match event {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => Some((key, modifiers)),
            _ => None,
        });
        keys.collect()
    })
}

impl Checks<'_> {
    pub fn keyboard(&mut self) {
        let hears =
            |remote: &Remote, key: Key| heard(remote).iter().any(|(heard, _)| *heard == key);
        let text = self.remote.center("mail(0).querySelector('p')");

        self.remote.click(text);
        let is_in_page = wait(|| has_focus(self.remote));
        self.check(
            "a click gives the page the keyboard",
            is_in_page,
            is_in_page,
        );
        self.remote.key(" ", 49, NO_KEYS);
        let moved = self.remote.wait_js("scrollY > 100");
        self.check("Space scrolls the page", moved, self.remote.js("scrollY"));

        let text = copied(|| {
            self.remote.key("a", 0, COMMAND);
            self.remote.key("c", 8, COMMAND);
        });
        let is_whole = text.contains("Zimowy przegląd") && text.contains("Przykładowo");
        self.check("Cmd+A and Cmd+C copy the mail", is_whole, text.len());

        self.remote.js("getSelection().empty()");
        self.remote.key("\t", 48, NO_KEYS);
        self.remote.key("\r", 36, NO_KEYS);
        let links = self.remote.run(|stage| std::mem::take(&mut stage.links));
        self.check("Tab and Enter follow a link", links.len() == 1, &links);

        hears(self.remote, Key::Escape);
        self.remote.key("+", 24, COMMAND);
        let heard = hears(self.remote, Key::Plus);
        self.check("Cmd+Plus in the page is for egui", heard, heard);
        self.remote.click([200.0, 400.0]);
        wait(|| has_focus(self.remote));
        self.remote.key("\u{1b}", 53, NO_KEYS);
        let heard = hears(self.remote, Key::Escape);
        self.check("Escape in the page is for egui", heard, heard);

        self.remote.click([200.0, 400.0]);
        wait(|| has_focus(self.remote));
        self.remote.click(FIELD);
        let is_back = wait(|| !has_focus(self.remote));
        self.check("a click above takes the keyboard back", is_back, is_back);
        self.remote.key("x", 7, NO_KEYS);
        let text = copied(|| {
            self.remote.key("a", 0, COMMAND);
            self.remote.key("c", 8, COMMAND);
            self.remote.key("v", 9, COMMAND);
            self.remote.key("v", 9, COMMAND);
        });
        let field = self.remote.run(|stage| stage.field.clone());
        self.check(
            "egui keeps its own copy and paste",
            text == "x" && field == "xx",
            (text, field),
        );

        self.remote.click([200.0, 400.0]);
        wait(|| has_focus(self.remote));
        self.remote.run(|stage| stage.view.place(None));
        let is_back = !has_focus(self.remote);
        self.check("hiding takes the keyboard back", is_back, is_back);
        self.remote.key("j", 38, NO_KEYS);
        let heard = hears(self.remote, Key::J);
        self.check("egui hears a key after that", heard, heard);
        self.remote.run(|stage| {
            let area = stage.area();
            stage.view.place(Some(area));
        });
        self.js("the page kept its place", "scrollY > 100", "true");
    }

    /// No click gives the page the keyboard here.
    pub fn reading_keys(&mut self) {
        // Everything in one go, as when Enter opens a mail
        self.remote.run(|stage| {
            stage
                .view
                .load(&page(&[NEWSLETTER, NEWSLETTER, NEWSLETTER]));
            let area = stage.area();
            stage.view.place(Some(area));
            stage.view.focus();
        });
        self.remote.wait_js("boxes.length === 3 && scrollY === 0");
        let is_there = has_focus(self.remote);
        self.check("the page takes the keyboard", is_there, is_there);
        heard(self.remote);

        let is_at_end = "scrollY + innerHeight >= document.documentElement.scrollHeight - 1";
        for (what, characters, code, expected) in [
            ("an arrow scrolls it", "\u{f701}", 125, "scrollY > 0"),
            ("Page Down turns a page", "\u{f72d}", 121, "scrollY > 500"),
            ("Home leads to its top", "\u{f729}", 115, "scrollY < 2"),
            ("Space turns a page", " ", 49, "scrollY > 500"),
            ("End leads to its end", "\u{f72b}", 119, is_at_end),
            // WebKit has no use for these any more
            ("where it stays", "\u{f72b}", 119, is_at_end),
            ("and stays", "\u{f701}", 125, is_at_end),
            ("and stays there", " ", 49, is_at_end),
        ] {
            self.remote.key(characters, code, NO_KEYS);
            // A key that comes while the page still moves ends anywhere
            wait(|| {
                let before = self.remote.js("scrollY");
                pause(150);
                self.remote.js("scrollY") == before
            });
            let is_right = self.remote.wait_js(expected);
            self.check(what, is_right, self.remote.js("scrollY"));
        }
        let keys = heard(self.remote);
        self.check("egui hears none of them", keys.is_empty(), &keys);

        // As after a click in the list, which leaves the keyboard with egui
        self.remote.key("\u{f729}", 115, NO_KEYS);
        self.remote.wait_js("scrollY < 2");
        self.remote.run(|stage| stage.view.unfocus());
        self.remote.key("\u{f72d}", 121, NO_KEYS);
        let keys = heard(self.remote);
        self.remote.run(|stage| {
            stage.view.focus();
            stage.view.repeat_key();
        });
        let is_right = self.remote.wait_js("scrollY > 500") && keys.len() == 1;
        self.check("the page repeats a key it missed", is_right, &keys);
    }

    /// The page has the keyboard, and gives on what is none of its business.
    pub fn keys_for_egui(&mut self) {
        self.remote.key("+", 24, COMMAND);
        let keys = heard(self.remote);
        self.check(
            "egui hears Cmd+Plus",
            keys.iter().any(|(key, _)| *key == Key::Plus),
            &keys,
        );
        let is_there = wait(|| has_focus(self.remote));
        self.check("and the page has the keyboard again", is_there, is_there);
        self.remote.key("\u{1b}", 53, NO_KEYS);
        let keys = heard(self.remote);
        self.check(
            "egui hears Escape alone",
            keys == [(Key::Escape, Modifiers::NONE)],
            &keys,
        );
    }

    pub fn ways_in_and_out(&mut self) {
        let links = "boxes.reduce((n, _, i) => n + mail(i).querySelectorAll('a').length, 0)";
        let links: usize = self.remote.js(links).parse().expect("a number");
        for (what, characters, held, expected) in [
            (
                "Tab leads out at the end",
                "\t",
                NO_KEYS,
                FocusDirection::Next,
            ),
            (
                "and Shift+Tab at the top",
                "\u{19}",
                SHIFT,
                FocusDirection::Previous,
            ),
        ] {
            self.remote.run(|stage| {
                stage.exits.clear();
                stage.view.focus();
            });
            let exits = |remote: &Remote| remote.run(|stage| stage.exits.clone());
            let mut presses = 0;
            while exits(self.remote).is_empty() && presses < 20 {
                self.remote.key(characters, 48, held);
                presses += 1;
            }
            let exits = exits(self.remote);
            let is_right = exits == [expected] && presses == links + 1;
            self.check(what, is_right, (&exits, presses, links));
            heard(self.remote);
            self.remote.key("j", 38, NO_KEYS);
            let keys = heard(self.remote);
            let is_egui = keys == [(Key::J, Modifiers::NONE)]
                && self.remote.run(|stage| stage.egui_has_focus());
            self.check("egui has the keyboard then", is_egui, &keys);
        }

        // Between Tab and the next frame of egui
        self.remote.run(|stage| {
            stage.view.focus();
            stage.window.selectKeyViewFollowingView(&stage.page);
            stage.key("k", 40, NO_KEYS);
        });
        pause(200);
        let keys = heard(self.remote);
        let is_right = keys == [(Key::K, Modifiers::NONE)];
        self.check("no key is lost on the way out", is_right, &keys);

        // A field of egui with the keyboard, then a click into the page
        self.remote.click(FIELD);
        let focused = |remote: &Remote| remote.run(|stage| stage.focused);
        let has_field = wait(|| focused(self.remote).is_some());
        self.remote.key("\t", 48, NO_KEYS);
        let is_egui = self.remote.run(|stage| stage.egui_has_focus());
        self.check("Tab in a field of egui is for egui", is_egui, is_egui);
        self.remote.click(FIELD);
        self.remote.click([200.0, 400.0]);
        let is_free = wait(|| has_focus(self.remote) && focused(self.remote).is_none());
        let what = "a click into the page takes the keyboard from egui";
        self.check(what, has_field && is_free, (has_field, is_free));
    }
}
