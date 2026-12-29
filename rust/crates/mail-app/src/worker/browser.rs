//! The language model in a browser: wllama behind `web/model.js`.

use super::ModelWorker;
use js_sys::{Error, Object, Reflect};
use mail_app_core::models::checked_answer;
use mail_app_core::{Effect, Event};
use mail_kernel::chat::{ChatMessage, render_prompt};
use mail_kernel::model::ModelFile;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::Path;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

// Described there. An error holds a text for the user.
#[wasm_bindgen(raw_module = "./model.js")]
extern "C" {
    #[wasm_bindgen(js_name = isInstalled)]
    async fn is_installed(file: &Object) -> JsValue;

    #[wasm_bindgen(catch)]
    async fn download(
        file: &Object,
        on_progress: &Closure<dyn Fn(f64)>,
    ) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(js_name = cancelDownload)]
    fn cancel_download();

    #[wasm_bindgen(catch)]
    async fn remove(file: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(catch)]
    async fn write(file: &Object, prompt: &str, sampling: &Object) -> Result<Answer, JsValue>;

    fn stop();

    async fn release();
}

#[wasm_bindgen]
extern "C" {
    /// What `write` gives back. Null when it was stopped.
    type Answer;

    #[wasm_bindgen(method, getter)]
    fn text(this: &Answer) -> String;

    #[wasm_bindgen(method, getter, js_name = isFinished)]
    fn is_finished(this: &Answer) -> bool;
}

pub struct BrowserWorker(Rc<Desk>);

/// Everything happens on the one thread of the page. The model itself has
/// threads of its own, so waiting for it costs nothing here.
struct Desk {
    model: ModelFile,
    file: Object,
    ctx: egui::Context,
    /// What takes time, in the order given. One at a time.
    waiting: RefCell<VecDeque<Effect>>,
    is_working: Cell<bool>,
    /// The job the model is writing, until it is stopped.
    job: Cell<Option<u64>>,
    events: RefCell<Vec<Event>>,
}

impl BrowserWorker {
    pub fn new(_: &Path, model: ModelFile, ctx: &egui::Context) -> BrowserWorker {
        BrowserWorker(Rc::new(Desk {
            file: object([
                ("name", model.file_name.into()),
                ("url", model.url.into()),
                ("bytes", (model.bytes as f64).into()),
                ("sha256", model.sha256.into()),
            ]),
            model,
            ctx: ctx.clone(),
            waiting: RefCell::default(),
            is_working: Cell::default(),
            job: Cell::default(),
            events: RefCell::default(),
        }))
    }
}

impl ModelWorker for BrowserWorker {
    fn run(&mut self, effect: Effect) {
        let desk = &self.0;
        match effect {
            Effect::StopSummary { job } => desk.stop(job),
            Effect::CancelDownload => desk.cancel_download(),
            effect => {
                desk.waiting.borrow_mut().push_back(effect);
                if !desk.is_working.replace(true) {
                    spawn_local(work(Rc::clone(desk)));
                }
            }
        }
    }

    fn take_events(&mut self) -> Vec<Event> {
        self.0.events.take()
    }
}

impl Drop for BrowserWorker {
    fn drop(&mut self) {
        self.0.waiting.borrow_mut().clear();
        self.0.job.set(None);
        stop();
        cancel_download();
        self.run(Effect::ReleaseModel);
    }
}

async fn work(desk: Rc<Desk>) {
    loop {
        // Not in the head of a `while let`: the queue would stay borrowed.
        let Some(effect) = desk.waiting.borrow_mut().pop_front() else {
            break;
        };
        desk.carry_out(effect).await;
    }
    desk.is_working.set(false);
}

impl Desk {
    async fn carry_out(self: &Rc<Self>, effect: Effect) {
        match effect {
            Effect::CheckModel => self.check().await,
            Effect::DownloadModel => {
                let event = self.download().await;
                self.send(event);
            }
            Effect::DeleteModel => {
                if let Err(error) = remove(&self.file).await {
                    log::error!("The model was not deleted: {}", text_of(&error));
                }
                // It is still there when another tab was reading it.
                self.check().await;
            }
            Effect::Summarize { job, messages } => {
                self.job.set(Some(job));
                let result = self.write(job, &messages).await;
                if result.is_err() && !self.has_model().await {
                    // Another tab, or the browser in need of space, has deleted
                    // it. The app has to know before it goes on with the next mail.
                    self.send(Event::ModelChecked { installed: false });
                }
                // A stopped job sends nothing.
                if self.job.take().is_some() {
                    self.send(Event::SummaryFinished { job, result });
                }
            }
            Effect::ReleaseModel => release().await,
            // The first two never wait, and links are not for this worker.
            Effect::StopSummary { .. } | Effect::CancelDownload | Effect::OpenUrl(_) => {}
        }
    }

    async fn check(&self) {
        let installed = self.has_model().await;
        self.send(Event::ModelChecked { installed });
    }

    async fn has_model(&self) -> bool {
        is_installed(&self.file).await.is_truthy()
    }

    async fn download(self: &Rc<Self>) -> Event {
        let desk = Rc::clone(self);
        let on_progress = Closure::new(move |done: f64| {
            desk.send(Event::DownloadProgress {
                done: done as u64,
                total: desk.model.bytes,
            });
        });
        match download(&self.file, &on_progress).await {
            Ok(is_there) if is_there.is_truthy() => Event::DownloadFinished(Ok(())),
            Ok(_) => Event::DownloadCancelled,
            Err(error) => Event::DownloadFinished(Err(text_of(&error))),
        }
    }

    async fn write(&self, job: u64, messages: &[ChatMessage]) -> Result<String, String> {
        let prompt = render_prompt(messages, &self.model.format).replace('\0', "");
        let sampling = self.model.sampling;
        // With the same seed a retry would end in the same empty answer.
        let seed = sampling.seed.wrapping_add(job as u32);
        // The names are those of llama.cpp's server.
        let sampling = object([
            ("temperature", sampling.temperature.into()),
            ("top_p", sampling.top_p.into()),
            ("top_k", sampling.top_k.into()),
            ("repeat_penalty", sampling.repeat_penalty.into()),
            ("seed", seed.into()),
            ("max_tokens", sampling.max_tokens.into()),
        ]);
        let answer = write(&self.file, &prompt, &sampling)
            .await
            .map_err(|error| text_of(&error))?;
        if answer.is_null() {
            // Stopped, so nobody will see it.
            return Err(String::new());
        }
        checked_answer(&self.model, answer.text(), answer.is_finished())
    }

    fn stop(&self, job: u64) {
        if self.job.get() == Some(job) {
            self.job.set(None);
            stop();
        }
        let is_other =
            |it: &Effect| !matches!(it, Effect::Summarize { job: number, .. } if *number == job);
        self.waiting.borrow_mut().retain(is_other);
    }

    fn cancel_download(&self) {
        let mut waiting = self.waiting.borrow_mut();
        let place = waiting.iter().position(|it| *it == Effect::DownloadModel);
        match place.and_then(|place| waiting.remove(place)) {
            Some(_) => self.send(Event::DownloadCancelled),
            None => cancel_download(),
        }
    }

    fn send(&self, event: Event) {
        let mut events = self.events.borrow_mut();
        let is_progress = |it: &Event| matches!(it, Event::DownloadProgress { .. });
        // Only the last word about the progress counts.
        if is_progress(&event) && events.last().is_some_and(is_progress) {
            events.pop();
        }
        events.push(event);
        self.ctx.request_repaint();
    }
}

fn object<const N: usize>(fields: [(&str, JsValue); N]) -> Object {
    let object = Object::new();
    for (name, value) in fields {
        // Fails only on a frozen object.
        let _ = Reflect::set(&object, &name.into(), &value);
    }
    object
}

fn text_of(error: &JsValue) -> String {
    match error.dyn_ref::<Error>() {
        Some(error) => error.message().into(),
        None => format!("{error:?}"),
    }
}
