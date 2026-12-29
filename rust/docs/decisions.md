# Decisions

One line of reason for each choice. Deliberate differences from the current app are in `../DIFFERENCES.md`, the choice
of the language model in `models.md`.

## Structure

| Choice | Reason |
|---|---|
| Crates `mail-kernel` (domain), `mail-app-core` (logic of the screens), `mail-app` (egui), `mail-llm` (llama.cpp), `mail-android`, `mail-golden` | The border of a crate is what keeps egui out of the logic; `cargo tree` proves it |
| `mail-app-core` takes `Intent` and `Event` and returns `Effect` | No threads, files or clock in the logic, so tests drive it with a scripted model and a fixed time |
| One `MailWindow` for all platforms, a platform hands over a `Shell` (web view, links, data folder) | The same screens everywhere, and a platform is a few hundred lines |
| Golden data recorded from the TypeScript code by `golden/record.mjs` | What the port has to do is measured, not remembered |
| Application id `com.jash.mailapp.rust` | Does not touch an installed current app |

## Libraries

| Library | Reason |
|---|---|
| eframe and egui 0.37 | The version that the pattern project runs on every platform; its iPhone fault (surface smaller than the window) is worked around in `ios/Scene.m`, 0.38 has the fix built in |
| wgpu natively, glow in the browser | WebGL runs where WebGPU does not yet |
| wry 0.58 on macOS and Windows | The only crate that puts the web view of the system into a window of winit and lets scripts be switched off; `egui_webview` needs egui 0.38 and cannot do that |
| `android.webkit.WebView`, `WKWebView` and a sandboxed `iframe`, written in the shells | wry wants to own the activity on Android and needs a window handle that eframe does not have on iOS |
| No web view on Linux | wry needs GTK there, which winit does not use |
| ammonia | Allow list for the markup of a mail, built on html5ever, the parser of Servo |
| html5ever, directly | Measures the nesting of a mail before ammonia sees it |
| jiff | Time zones and calendar days, also in the browser and on Android |
| sys-locale | The locale for dates on all six targets |
| llama-cpp-2 from git (`6edb00f`) | Metal, Vulkan and Android are ready; the release on crates.io does not know LFM3 |
| `@wllama/wllama` 4.1.0 in the browser | llama.cpp as WebAssembly with threads and WebGPU; `llama-cpp-2` refuses `wasm32-unknown-unknown` |
| ureq with rustls and ring | Small blocking client for a download on a thread of its own, without OpenSSL on any target |
| ring for SHA-256 | Already in the tree, and fast in debug builds too |
| GameActivity (`android-activity`), jni | Text input will need it in stage 2 |
| winit, directly in `mail-android` | eframe's own start never returns when Android ends the activity |
| egui_kittest | Drives the window without a window, with the same accessibility tree that a screen reader gets |
| Inter (SIL OFL 1.1) | egui needs a font file; variable weights from 300 to 700 in 300 KB, all Polish letters |
| SimpleLineIcons (MIT) | The icons of the current app |

## Building

| Choice | Reason |
|---|---|
| cargo-xwin for Windows, cargo-zigbuild for Linux, `tools/env-*.sh` | Both link on this Mac, llama.cpp included; the C runtime is linked in, so the `.exe` needs no installer |
| CPU only, but for Macs, iPhones and browsers with WebGPU | Vulkan differs from driver to driver and is not tried yet, and Metal in the iOS simulator gives wrong numbers |
| On Android the weights stay in the mapped file | 1.4 GB in place of 2.6 GB, for about twice the time to read a prompt |
| The browser version sends `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: credentialless` | Threads need both. The first one cuts off the popup of a sign-in: decide again in stage 2 |
| Processor features ARMv8.2 with dotprod, and AVX2 on PCs | Phones and PCs of the last eight years; older ones get a clear message in place of a crash |
| Model files are downloaded by the user, from a fixed revision, with size and SHA-256 | They are not in the package and not in git, and the server cannot swap them |
