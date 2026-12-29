//! The calls between the window and `MainActivity`, in both directions.
//!
//! The methods of the activity return at once and do their work on the UI
//! thread. Waiting for it here could be a deadlock: when the activity stops,
//! that thread waits for this one.

use crate::event_loop;
use android_activity::AndroidApp;
use eframe::egui;
use jni::objects::{JClass, JString};
use jni::refs::Global;
use jni::{Env, JavaVM, bind_java_type, errors, sys};
use mail_app::signals;
use std::sync::{Mutex, MutexGuard, PoisonError};

bind_java_type! {
    pub MainActivity => com.jash.mailapp.rust.MainActivity,
    methods {
        fn open_page() -> jboolean,
        fn load_page(page: JString),
        fn place_page(left: jint, top: jint, width: jint, height: jint),
        fn hide_page(),
        fn open_url(url: JString),
        fn keep_screen_on(on: jboolean),
    },
    native_methods_error_policy = errors::LogErrorAndDefault,
    native_methods {
        static extern fn back() -> jboolean,
        static extern fn follow_link(url: JString),
        static extern fn page_lost(),
        static extern fn close(),
    },
}

/// What happened to the page since the last frame.
#[derive(Default)]
pub struct News {
    pub links: Vec<String>,
    pub is_page_lost: bool,
}

/// The window that runs now, with the news it has not read yet.
struct Window {
    ctx: Option<egui::Context>,
    news: News,
}

static WINDOW: Mutex<Window> = Mutex::new(Window {
    ctx: None,
    news: News {
        links: Vec::new(),
        is_page_lost: false,
    },
});

fn window() -> MutexGuard<'static, Window> {
    WINDOW.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Starts to collect the news for a new window.
pub fn connect(ctx: &egui::Context) {
    *window() = Window {
        ctx: Some(ctx.clone()),
        news: News::default(),
    };
}

pub fn take_news() -> News {
    std::mem::take(&mut window().news)
}

fn tell(news: impl FnOnce(&mut News)) {
    let mut window = window();
    news(&mut window.news);
    if let Some(ctx) = &window.ctx {
        ctx.request_repaint();
    }
}

impl MainActivityNativeInterface for MainActivityAPI {
    type Error = errors::Error;

    fn back<'local>(_: &mut Env<'local>, _: JClass<'local>) -> errors::Result<sys::jboolean> {
        let can_go_back = signals::can_go_back();
        if can_go_back {
            signals::back();
        }
        Ok(can_go_back)
    }

    fn follow_link<'local>(
        env: &mut Env<'local>,
        _: JClass<'local>,
        url: JString<'local>,
    ) -> errors::Result<()> {
        let url = url.try_to_string(env)?;
        tell(|news| news.links.push(url));
        Ok(())
    }

    fn page_lost<'local>(_: &mut Env<'local>, _: JClass<'local>) -> errors::Result<()> {
        tell(|news| news.is_page_lost = true);
        Ok(())
    }

    fn close<'local>(_: &mut Env<'local>, _: JClass<'local>) -> errors::Result<()> {
        event_loop::close();
        Ok(())
    }
}

pub fn open_url(app: &AndroidApp, url: &str) {
    call(app, |env, activity| {
        let url = JString::from_str(env, url)?;
        activity.open_url(env, &url)
    });
}

pub fn keep_screen_on(app: &AndroidApp, on: bool) {
    call(app, |env, activity| activity.keep_screen_on(env, on));
}

/// Calls the activity. An exception there is logged, not passed on.
pub fn call<T: Default>(
    app: &AndroidApp,
    method: impl FnOnce(&mut Env<'_>, &MainActivity<'_>) -> errors::Result<T>,
) -> T {
    // SAFETY: the pointer is the machine this process runs in.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let result = vm.attach_current_thread(|env| {
        let activity = app.activity_as_ptr().cast();
        // SAFETY: a global reference that lives as long as `app`.
        let activity = unsafe { env.as_cast_raw::<Global<MainActivity<'static>>>(&activity)? };
        method(env, activity.as_ref())
    });
    result.unwrap_or_else(|error: errors::Error| {
        log::error!("the activity: {error}");
        T::default()
    })
}
