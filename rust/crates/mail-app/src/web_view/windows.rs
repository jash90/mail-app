//! What wry leaves to the app on Windows.

use super::desktop::Reports;
use egui::FocusDirection;
use std::rc::Rc;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_MOVE_FOCUS_REASON_PREVIOUS, COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
};
use webview2_com::{MoveFocusRequestedEventHandler, ProcessFailedEventHandler};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{HSTRING, PCWSTR, w};
use wry::WebViewExtWindows as _;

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

pub fn on_lost_page(view: &wry::WebView, callback: impl Fn() + 'static) -> wry::Result<()> {
    let handler = ProcessFailedEventHandler::create(Box::new(move |_, event| {
        let mut kind = Default::default();
        if let Some(event) = event {
            // SAFETY: the pointer is valid for the call.
            unsafe { event.ProcessFailedKind(&mut kind) }?;
        }
        if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
            callback();
        }
        Ok(())
    }));
    // SAFETY: as above. The token would only serve to remove the handler.
    unsafe { view.webview().add_ProcessFailed(&handler, &mut 0) }?;
    Ok(())
}

/// Tab went past the last link of the page, or Shift+Tab past the first.
pub fn on_exit(view: &wry::WebView, reports: Rc<Reports>) -> wry::Result<()> {
    let handler = MoveFocusRequestedEventHandler::create(Box::new(move |_, event| {
        let mut reason = Default::default();
        if let Some(event) = event {
            // SAFETY: the pointer is valid for the call.
            unsafe {
                event.Reason(&mut reason)?;
                event.SetHandled(true)?;
            }
        }
        reports.walk_out(if reason == COREWEBVIEW2_MOVE_FOCUS_REASON_PREVIOUS {
            FocusDirection::Previous
        } else {
            FocusDirection::Next
        });
        Ok(())
    }));
    // SAFETY: as above. The token would only serve to remove the handler.
    unsafe { view.controller().add_MoveFocusRequested(&handler, &mut 0) }?;
    Ok(())
}
