# What is left

State of 2026-12-29. Stage 1 meets its acceptance criteria on demo data; the points below were found by the final review
and are not fixed. What later stages add stands row by row in `parity.csv`.

## Stage 1: wrong for the user

- [ ] **Language of a summary** (`mail-kernel/src/on_device.rs`): a short Polish mail without Polish letters can get an
  English summary, and an English mail with a Polish signature a Polish one. Know more common words of mail (faktura,
  kwota, termin, spotkanie, …) and endings, or use a small trigram detector; a name alone must not decide.
- [ ] **Control tokens** (`mail-llm/src/engine.rs`, `mail-app/src/worker/browser.rs`): NUL characters are removed after
  the check for control tokens, so a mail can put one together. Remove them in `mail-kernel/src/chat.rs` before it.
- [ ] **Mail that freezes the window** (`mail-kernel/src/html/{sanitize,measure}.rs`): about 1 MB with thousands of
  attributes in one tag, or with a long text full of escapes, takes seconds to minutes. Limit both before the parser,
  or build the page off the drawing thread.
- [ ] **Hidden fallbacks** (`html/sanitize.rs`): the content of `noscript`, `iframe`, `noembed`, `noframes` and `xmp`
  shows as source text. Remove it with the element.
- [ ] **Lost markup** (`html/sanitize.rs`): `hidden` and image maps (`usemap`, `map`, `area`) are dropped.
- [ ] **Fixed-width text** (`html/style.rs`): `pre` in an HTML mail loses its font. The rule was meant only for mails
  without HTML; give those a class of their own.
- [ ] **Addresses without slashes** (`html/sanitize.rs`): in the browser `https:logout` still leads into the app.
- [ ] **Pictures on Android** (`PageView.java`): they stay in the cache after the mail is closed. The other platforms
  use a private session.
- [ ] **Orders in a mail**: a plain sentence can dictate the summary. The measured prompt should stay; decide on a hint
  on the card, or on senders whose mail is not summarized.
- [ ] **Keyboard on Windows**: after a click into a mail the first arrow or Page Down only moves the keyboard there.
- [ ] **Known gaps of egui**: text size of the system, order of the words in Arabic and Hebrew.

## Stage 1: before anybody else gets a build

- [ ] Licence texts of the fonts, llama.cpp, wllama, AndroidX and the crates in every program.
- [ ] A run on a real iPhone, a real Android phone and a real Windows PC. The x86-64 Windows program has never run with
  WebView2. On Windows start with `cargo run -p mail-app --example web_view_probe`.
- [ ] The whole path once more on every platform: it was walked shortly before the last merge. After it, tests and
  compilation were repeated, not the path.

## Stage 1: code

- [ ] Tests for the content policy of the page, the exact text of the prompt and the sampling values.
- [ ] CI for `rust/` (fmt, clippy, tests, wasm32) and a `rust-toolchain.toml`; `rust/` in the ignores of ESLint.
- [ ] `tools/env-aarch64-apple-ios-sim.sh`: the command at its top does not link the app, `ios/build-sim.sh` does.
- [ ] `mail-llm/src/download/tests.rs` has more than 500 lines.
- [ ] Values that stand in several places: prompt formats, engine settings, version of the app.
- [ ] The comment on finding the thread in `mail-app/src/views/mod.rs` is wrong: a narrow window looks twice a frame.
- [ ] `ModelFile::license` is shown nowhere.

## Before the first line of stage 2

- [ ] Split `Effect` into those for the model and the rest, so that mail does not pass through the model workers.
- [ ] `ThreadView::Loading`, events for threads and messages that arrive, and an effect that asks for the messages.
- [ ] OAuth clients: Desktop, Android (package and SHA-1), iOS (bundle id), Web (no refresh token).
- [ ] The isolation headers of the browser version cut off the popup of a sign-in; see `decisions.md`.
- [ ] First risk to try: typing on Android, iOS and in the browser.
