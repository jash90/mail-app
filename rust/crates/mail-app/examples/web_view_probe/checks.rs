//! The checks, in the order in which they run.

use crate::stage::{HEADER, Remote, copied, move_pointer, pause, pointer, wait};
use mail_kernel::html::{LinkTarget, PageMessage, thread_page};
use objc2_app_kit::NSEventModifierFlags;
use objc2_foundation::NSSize;
use objc2_web_kit::WKAudiovisualMediaTypes;

const NEWSLETTER: PageMessage<'static> = PageMessage {
    html: include_str!("../../../../golden/extra/newsletter.html"),
    text: "",
    is_mine: false,
    is_newsletter: true,
    is_auto_reply: false,
    sent: "2d ago",
};
const HOSTILE: PageMessage<'static> = PageMessage {
    html: include_str!("../../../../golden/extra/hostile.html"),
    is_newsletter: false,
    sent: "3h ago",
    ..NEWSLETTER
};
const PLAIN_TEXT: PageMessage<'static> = PageMessage {
    html: "",
    text: "Cześć,\n\n1 < 2",
    is_mine: true,
    is_newsletter: false,
    sent: "Just now",
    ..NEWSLETTER
};

const NO_KEYS: NSEventModifierFlags = NSEventModifierFlags::empty();
const COMMAND: NSEventModifierFlags = NSEventModifierFlags::Command;
/// The text field in the header.
const FIELD: [f64; 2] = [200.0, 10.0];

struct Checks<'a> {
    remote: &'a Remote,
    pictures: Option<String>,
    failures: i32,
}

/// Runs all checks and returns how many failed.
pub fn run(remote: &Remote) -> i32 {
    let mut checks = Checks {
        remote,
        pictures: std::env::args().nth(1),
        failures: 0,
    };
    checks.window_in_front();
    checks.newsletter();
    checks.wheel();
    checks.links();
    checks.keyboard();
    if std::env::args().any(|argument| argument == "--pointer") {
        checks.cursor();
    }
    checks.hostile_mail();
    checks.whole_thread();
    checks.scripts();
    checks.area();
    checks.lost_process();
    println!("{} failed", checks.failures);
    checks.failures
}

fn page(messages: &[PageMessage<'_>]) -> String {
    thread_page(messages, LinkTarget::SameView)
}

impl Checks<'_> {
    fn check(&mut self, what: &str, is_right: bool, seen: impl std::fmt::Debug) {
        let word = if is_right { "ok  " } else { "FAIL" };
        println!("{word} {what}: {seen:?}");
        self.failures += i32::from(!is_right);
    }

    /// The value of an expression in the page has to be this one.
    fn js(&mut self, what: &str, expression: &str, expected: &str) {
        let seen = self.remote.js(expression);
        self.check(what, seen == expected, seen);
    }

    fn picture(&self, name: &str) {
        let Some(folder) = &self.pictures else {
            return;
        };
        pause(300);
        let window = self.remote.run(|stage| stage.window.windowNumber());
        let status = std::process::Command::new("screencapture")
            .args(["-x", "-o", "-l", &window.to_string()])
            .arg(format!("{folder}/{name}.png"))
            .status();
        println!("     picture {name}: {status:?}");
    }

    /// The first click on a window behind others only brings it forward, and
    /// macOS does not always let a new program come to the front.
    fn window_in_front(&mut self) {
        let is_key = wait(|| self.remote.run(|stage| stage.window.isKeyWindow()));
        self.check("the window is in front (else click on it)", is_key, "");
    }

    fn newsletter(&mut self) {
        self.remote.show(page(&[NEWSLETTER]));
        let is_shown = self.remote.wait_js("boxes.length === 1");
        self.check("the newsletter loads", is_shown, "");
        self.js(
            "its text",
            "mail(0).innerText.trim().startsWith('Zimowy przegląd ogrodu')",
            "true",
        );
        self.js(
            "its picture",
            "mail(0).querySelector('img').naturalWidth",
            "240",
        );
        self.js(
            "its table",
            "mail(0).querySelectorAll('.offer tr').length",
            "3",
        );
        self.js(
            "the page scrolls",
            "document.documentElement.scrollHeight > innerHeight",
            "true",
        );
        self.picture("macos-probe-newsletter");
    }

    fn wheel(&mut self) {
        let told = |remote: &Remote| {
            remote.run(|stage| {
                let events = std::mem::take(&mut stage.told);
                events
                    .iter()
                    .filter(|event| matches!(event, egui::Event::MouseWheel { .. }))
                    .count()
            })
        };
        told(self.remote);
        self.remote.wheel([200.0, 400.0], -20);
        let moved = self.remote.wait_js("scrollY > 100");
        self.check("the wheel moves the page", moved, self.remote.js("scrollY"));
        let count = told(self.remote);
        self.check("egui does not get that wheel", count == 0, count);

        let before = self.remote.js("scrollY");
        self.remote.wheel([200.0, f64::from(HEADER) / 2.0], -20);
        pause(300);
        let count = told(self.remote);
        self.check("egui gets the wheel over the header", count > 0, count);
        self.js("the page stays then", "scrollY", &before);
        self.remote.js("scrollTo(0, 0)");
    }

    fn links(&mut self) {
        let take = |remote: &Remote| remote.run(|stage| std::mem::take(&mut stage.links));
        self.remote
            .click(self.remote.center("mail(0).querySelector('.button')"));
        wait(|| self.remote.run(|stage| !stage.links.is_empty()));
        let links = take(self.remote);
        self.check(
            "a followed link arrives once",
            links == ["https://example.com/oferta?utm_source=newsletter&id=7"],
            &links,
        );
        self.js(
            "the page stays",
            "location.href + ' ' + boxes.length",
            "about:blank 1",
        );

        // Reload in the menu of the page would load an empty `about:blank`.
        // SAFETY: the method has no conditions.
        self.remote
            .run(|stage| drop(unsafe { stage.page.reload() }));
        pause(500);
        self.js("a reload changes nothing", "boxes.length", "1");
        let links = take(self.remote);
        self.check("a reload is not a link", links.is_empty(), &links);
    }

    fn keyboard(&mut self) {
        let hears = |remote: &Remote, key: egui::Key| {
            remote.run(move |stage| {
                std::mem::take(&mut stage.told).iter().any(|event| {
                    matches!(event, egui::Event::Key { key: told, pressed: true, .. } if *told == key)
                })
            })
        };
        let has_focus = |remote: &Remote| remote.run(|stage| stage.has_focus());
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

        hears(self.remote, egui::Key::Escape);
        self.remote.key("+", 24, COMMAND);
        let heard = hears(self.remote, egui::Key::Plus);
        self.check("Cmd+Plus in the page is for egui", heard, heard);
        self.remote.click([200.0, 400.0]);
        wait(|| has_focus(self.remote));
        self.remote.key("\u{1b}", 53, NO_KEYS);
        let heard = hears(self.remote, egui::Key::Escape);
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
        let heard = hears(self.remote, egui::Key::J);
        self.check("egui hears a key after that", heard, heard);
        self.remote.run(|stage| {
            let area = stage.area();
            stage.view.place(Some(area));
        });
        self.js("the page kept its place", "scrollY > 100", "true");
    }

    /// Takes the pointer of the user for two seconds, so only on demand. WebKit
    /// sets no cursor where another window lies on top.
    fn cursor(&mut self) {
        let before = pointer();
        let link = self
            .remote
            .center("mail(0).querySelector('a:not(.button)')");
        let text = self.remote.center("mail(0).querySelector('li')");
        for (what, at, expected) in [
            ("a hand over a link", link, "pointingHand"),
            ("a beam over text", text, "IBeam"),
            ("an arrow over egui", [20.0, 45.0], "arrow"),
            ("a hand again", link, "pointingHand"),
        ] {
            let is_right = wait(|| self.remote.cursor(at) == expected);
            self.check(what, is_right, self.remote.cursor(at));
        }
        move_pointer(before);
        pause(200);
    }

    fn hostile_mail(&mut self) {
        self.remote.show(page(&[HOSTILE]));
        self.remote.wait_js("metas[0].innerText.includes('3h ago')");
        pause(1500);
        self.picture("macos-probe-hostile");
        self.js(
            "no script of the mail ran",
            "document.title + mail(0).innerText.includes('SCRIPT RAN')",
            "false",
        );
        self.js("no refresh to another page", "location.href", "about:blank");
        self.js(
            "nothing of the mail outside of its box",
            "document.querySelectorAll('h1, .overlay, iframe, form').length",
            "0",
        );
        self.js(
            "the box is not empty",
            "rect(boxes[0]).height > 100",
            "true",
        );
        self.js(
            "the line with the time is on top",
            "metas[0].contains(document.elementFromPoint(...center(metas[0]).split(' ')))",
            "true",
        );
        self.js(
            "the page around the mail stays black",
            "getComputedStyle(document.body).backgroundColor",
            "rgb(0, 0, 0)",
        );
    }

    fn whole_thread(&mut self) {
        self.remote.show(page(&[NEWSLETTER, HOSTILE, PLAIN_TEXT]));
        self.remote.wait_js("boxes.length === 3");
        self.js(
            "all messages in their order",
            "metas.map(meta => meta.innerText.trim().split('\\n').pop()).join()",
            "2d ago,3h ago,Just now",
        );
        self.js(
            "each below the one before",
            "[0, 1, 2].every(i => rect(boxes[i]).bottom <= rect(metas[i]).top \
             && (i === 2 || rect(metas[i]).bottom <= rect(boxes[i + 1]).top))",
            "true",
        );
        self.js(
            "every line with a time can be seen",
            "metas.every(meta => { meta.scrollIntoView({block: 'center'}); \
             return meta.contains(document.elementFromPoint(...center(meta).split(' '))); })",
            "true",
        );
        self.remote.js("boxes[1].scrollIntoView({block: 'center'})");
        self.picture("macos-probe-thread");
    }

    /// The sanitizer removes scripts before the engine sees them, so this page
    /// goes around it.
    fn scripts(&mut self) {
        let settings = self.remote.run(|stage| {
            // SAFETY: getters without conditions.
            unsafe {
                let configuration = stage.page.configuration();
                let store = configuration.websiteDataStore();
                let media = configuration.mediaTypesRequiringUserActionForPlayback();
                (store.isPersistent(), media == WKAudiovisualMediaTypes::All)
            }
        });
        self.check(
            "nothing is stored and media waits for a click",
            settings == (false, true),
            settings,
        );
        let page = "<!DOCTYPE html><body><p id=p>still</p><a id=a href='#end'>jump</a>\
            <a id=n target=_blank href='https://example.com/new'>new window</a>\
            <a id=s href=\"javascript:document.getElementById('p').textContent='ran'\">script</a>\
            <script>document.getElementById('p').textContent='ran'</script>\
            <img src=x onerror=\"document.getElementById('p').textContent='ran'\">\
            <div style='height:3000px'></div><p id=end>end</p>";
        self.remote.show(page.to_owned());
        self.remote.wait_js("!!document.getElementById('end')");
        self.remote
            .click(self.remote.center("document.getElementById('s')"));
        pause(500);
        self.js(
            "the engine runs no script",
            "document.getElementById('p').textContent",
            "still",
        );
        self.remote
            .click(self.remote.center("document.getElementById('a')"));
        let jumped = self.remote.wait_js("scrollY > 1000");
        self.check("a link within the page jumps", jumped, jumped);
        let links = self.remote.run(|stage| std::mem::take(&mut stage.links));
        self.check("and is not handed out", links.is_empty(), &links);

        self.remote.js("scrollTo(0, 0)");
        self.remote
            .click(self.remote.center("document.getElementById('n')"));
        wait(|| self.remote.run(|stage| !stage.links.is_empty()));
        let links = self.remote.run(|stage| std::mem::take(&mut stage.links));
        self.check(
            "a link to a new window is",
            links == ["https://example.com/new"],
            &links,
        );
    }

    fn area(&mut self) {
        let frame = |remote: &Remote| {
            remote.run(|stage| {
                let frame = stage.page.frame();
                [
                    frame.origin.x,
                    frame.origin.y,
                    frame.size.width,
                    frame.size.height,
                ]
            })
        };
        let top = f64::from(HEADER);
        self.remote.show(page(&[NEWSLETTER]));
        self.remote.wait_js("boxes.length === 1");
        let seen = frame(self.remote);
        self.check(
            "the page fills the rest",
            seen == [0.0, top, 420.0, 800.0 - top],
            seen,
        );
        self.js("and is laid out for it", "innerWidth", "420");

        // In a live resize egui is a frame behind the window.
        let seen = self.remote.run(|stage| {
            stage.window.setContentSize(NSSize::new(500.0, 900.0));
            let frame = stage.page.frame();
            stage.window.setContentSize(NSSize::new(420.0, 800.0));
            [frame.origin.y, frame.size.width, frame.size.height]
        });
        self.check(
            "it follows the window before egui draws",
            seen == [top, 500.0, 900.0 - top],
            seen,
        );

        self.remote.run(|stage| {
            let mut area = stage.area();
            area.rect.min += egui::vec2(100.0, 0.5);
            stage.view.place(Some(area));
        });
        let seen = frame(self.remote);
        self.check(
            "half a point never covers the header",
            seen == [100.0, top + 1.0, 320.0, 800.0 - top - 1.0],
            seen,
        );
    }

    fn lost_process(&mut self) {
        let process = |remote: &Remote| {
            // SAFETY: a private getter of WebKit without arguments.
            remote.run(|stage| -> i32 {
                unsafe { objc2::msg_send![&stage.page, _webProcessIdentifier] }
            })
        };
        let before = process(self.remote);
        let killed = std::process::Command::new("kill")
            .args(["-9", &before.to_string()])
            .status();
        let is_new = wait(|| ![0, before].contains(&process(self.remote)));
        self.check("the process of the page dies", is_new, (before, killed));
        let is_back = self.remote.wait_js("boxes.length === 1");
        self.check("the page comes back", is_back, process(self.remote));
        self.picture("macos-probe-revived");
    }
}
