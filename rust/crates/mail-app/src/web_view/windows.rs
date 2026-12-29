//! What wry leaves to the app on Windows: where the browser gets a page from,
//! which keys egui gets while the page has the keyboard, and what died.

#[cfg(test)]
mod tests;

use super::desktop::Reports;
use egui::FocusDirection;
use std::borrow::Cow;
use std::num::NonZeroIsize;
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN, COREWEBVIEW2_KEY_EVENT_KIND_KEY_UP,
    COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN, COREWEBVIEW2_MOVE_FOCUS_REASON_PREVIOUS,
    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
    ICoreWebView2AcceleratorKeyPressedEventHandler,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, FocusChangedEventHandler, MoveFocusRequestedEventHandler,
    ProcessFailedEventHandler,
};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VIRTUAL_KEY, VK_A, VK_APPS, VK_C, VK_CAPITAL, VK_CONTROL, VK_DOWN, VK_END,
    VK_HOME, VK_INSERT, VK_LEFT, VK_LWIN, VK_MENU, VK_NEXT, VK_NUMLOCK, VK_PRIOR, VK_RETURN,
    VK_RIGHT, VK_RWIN, VK_SCROLL, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    GetParent, PostMessageW, SW_SHOWNORMAL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};
use windows::core::{HSTRING, PCWSTR, w};
use wry::http::header::{CONTENT_TYPE, HeaderValue, REFERRER_POLICY};
use wry::http::{Response, StatusCode};
use wry::raw_window_handle::{Win32WindowHandle, WindowHandle};
use wry::{WebViewBuilder, WebViewExtWindows as _};

/// Hands a link to the program the system has for it. egui would give all of
/// them to the web browser, mail addresses included.
pub fn open_url(_: &egui::Context, url: &str) {
    let (url, none) = (HSTRING::from(url), PCWSTR::null());
    // SAFETY: the strings end with a zero and outlive the call.
    unsafe { ShellExecuteW(None, w!("open"), &url, none, none, SW_SHOWNORMAL) };
}

/// The WebView2 runtime can be missing, and it reads the shadow trees that
/// hold the mails since version 111. Before that a page would be empty.
pub fn shows_pages() -> bool {
    let version = wry::webview_version().unwrap_or_default();
    let major = version.split('.').next().and_then(|part| part.parse().ok());
    major.is_some_and(|major: u32| major >= 111)
}

/// wry answers every `http` host that begins with this and a dot, so no picture
/// in a mail may come from such a host.
const SCHEME: &str = "thread-page";
const ADDRESS: &str = "http://thread-page.localhost/";

/// Whether an address is a page of [`Pages`] and not a link.
pub fn is_own_page(url: &str) -> bool {
    url.starts_with(ADDRESS)
}

/// Gives the browser its pages. As text it takes no more than 2 MB, and a
/// thread can be larger.
#[derive(Clone, Default)]
pub struct Pages(Arc<Mutex<Loaded>>);

#[derive(Default)]
struct Loaded {
    page: String,
    number: u32,
}

impl Pages {
    pub fn serve<'a>(&self, builder: WebViewBuilder<'a>) -> WebViewBuilder<'a> {
        let pages = self.clone();
        builder.with_custom_protocol(SCHEME.into(), move |_, request| {
            pages.answer(request.uri().path())
        })
    }

    pub fn load(&self, view: &wry::WebView, page: &str) -> wry::Result<()> {
        view.load_url(&self.put(page))
    }

    /// The address of the page. Each load has another one, so that none passes
    /// for a reload, which would keep the place read up to.
    fn put(&self, page: &str) -> String {
        let mut loaded = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        page.clone_into(&mut loaded.page);
        loaded.number += 1;
        format!("{ADDRESS}{}", loaded.number)
    }

    fn answer(&self, path: &str) -> Response<Cow<'static, [u8]>> {
        let loaded = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let is_loaded = path == format!("/{}", loaded.number);
        let page = if is_loaded { &loaded.page } else { "" };
        let mut answer = Response::new(Cow::Owned(page.as_bytes().to_vec()));
        if !is_loaded {
            *answer.status_mut() = StatusCode::NOT_FOUND;
        }
        let headers = answer.headers_mut();
        let html = HeaderValue::from_static("text/html; charset=utf-8");
        headers.insert(CONTENT_TYPE, html);
        // A picture in a mail must not learn the address of this page
        headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
        answer
    }
}

/// Listens to what wry does not pass on.
pub fn attach(view: &wry::WebView, reports: &Rc<Reports>) -> wry::Result<()> {
    let (lost, left, entered) = (Rc::clone(reports), Rc::clone(reports), Rc::clone(reports));
    let process_failed = ProcessFailedEventHandler::create(Box::new(move |_, event| {
        let Some(event) = event else { return Ok(()) };
        let mut kind = Default::default();
        // SAFETY: the pointer is valid for the call.
        unsafe { event.ProcessFailedKind(&mut kind) }?;
        match kind {
            COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => lost.lose_view(),
            COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => lost.lose_page(),
            // The browser starts the others again by itself
            _ => {}
        }
        Ok(())
    }));
    // Tab went past the last link of the page, or Shift+Tab past the first
    let tabbed_out = MoveFocusRequestedEventHandler::create(Box::new(move |_, event| {
        let mut reason = Default::default();
        if let Some(event) = event {
            // SAFETY: the pointer is valid for the call.
            unsafe {
                event.Reason(&mut reason)?;
                event.SetHandled(true)?;
            }
        }
        left.walk_out(if reason == COREWEBVIEW2_MOVE_FOCUS_REASON_PREVIOUS {
            FocusDirection::Previous
        } else {
            FocusDirection::Next
        });
        Ok(())
    }));
    let got_focus = FocusChangedEventHandler::create(Box::new(move |_, _| {
        entered.get_focus();
        Ok(())
    }));
    // SAFETY: the pointers are valid for the calls. The tokens would only serve
    // to remove the handlers.
    unsafe {
        view.webview().add_ProcessFailed(&process_failed, &mut 0)?;
        view.controller()
            .add_MoveFocusRequested(&tabbed_out, &mut 0)?;
        view.controller().add_GotFocus(&got_focus, &mut 0)?;
        view.controller()
            .add_AcceleratorKeyPressed(&key_pressed(view, reports)?, &mut 0)?;
    }
    Ok(())
}

/// They scroll the page, select in it, walk along its links and open its menu.
const PAGE_KEYS: [VIRTUAL_KEY; 12] = [
    VK_RETURN, VK_TAB, VK_SPACE, VK_HOME, VK_PRIOR, VK_END, VK_NEXT, VK_LEFT, VK_RIGHT, VK_UP,
    VK_DOWN, VK_APPS,
];

/// The beginning of a shortcut. If it left the page, the C of Ctrl+C would
/// follow it.
const MODIFIERS: [VIRTUAL_KEY; 8] = [
    VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN, VK_CAPITAL, VK_NUMLOCK, VK_SCROLL,
];

/// Whether a key is for the page, by the same rule as on macOS. Only letters
/// without Ctrl stay there too: the browser does not report them.
fn stays_in_page(key: VIRTUAL_KEY, has_ctrl: bool, has_alt: bool) -> bool {
    let copies = has_ctrl && [VK_A, VK_C, VK_INSERT].contains(&key);
    MODIFIERS.contains(&key) || !has_alt && (copies || PAGE_KEYS.contains(&key))
}

/// Hands every other key to the window of winit, and the keyboard with it. The
/// browser would keep them, Escape for one.
fn key_pressed(
    view: &wry::WebView,
    reports: &Rc<Reports>,
) -> wry::Result<ICoreWebView2AcceleratorKeyPressedEventHandler> {
    // SAFETY: the view is alive.
    let window = unsafe { GetParent(view.hwnd()) }?;
    let reports = Rc::clone(reports);
    let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, event| {
        let Some(event) = event else { return Ok(()) };
        let (mut kind, mut key, mut details) = Default::default();
        // SAFETY: the pointers are valid for the calls, and winit's window
        // outlives the view.
        unsafe {
            event.KeyEventKind(&mut kind)?;
            event.VirtualKey(&mut key)?;
            event.KeyEventLParam(&mut details)?;
            let is_down = |key: VIRTUAL_KEY| GetKeyState(key.0.into()) < 0;
            if stays_in_page(
                VIRTUAL_KEY(key as u16),
                is_down(VK_CONTROL),
                is_down(VK_MENU),
            ) {
                return Ok(());
            }
            event.SetHandled(true)?;
            let (message, is_press) = match kind {
                COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN => (WM_KEYDOWN, true),
                COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN => (WM_SYSKEYDOWN, true),
                COREWEBVIEW2_KEY_EVENT_KIND_KEY_UP => (WM_KEYUP, false),
                _ => (WM_SYSKEYUP, false),
            };
            let details = LPARAM(details as u32 as isize);
            PostMessageW(Some(window), message, WPARAM(key as usize), details)?;
            // The end of a key that was pressed before the page had the
            // keyboard takes nothing away from it
            if is_press {
                reports.leave_page();
            }
        }
        Ok(())
    }));
    Ok(handler)
}

/// The window that holds a view, for the one that takes its place.
pub fn window_of(view: &wry::WebView) -> wry::Result<WindowHandle<'static>> {
    // SAFETY: the view is alive, and the caller keeps the view it makes no
    // longer than winit's window.
    unsafe {
        let window = GetParent(view.hwnd())?;
        let window = NonZeroIsize::new(window.0 as isize).ok_or(windows::core::Error::empty())?;
        Ok(WindowHandle::borrow_raw(
            Win32WindowHandle::new(window).into(),
        ))
    }
}
