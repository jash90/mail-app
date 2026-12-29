//! What wry leaves to the app on macOS: how the page moves with the window, who
//! gets the keys, which cursor lies over it and how a screen reader finds it.

use super::desktop::Reports;
use block2::RcBlock;
use egui::FocusDirection;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{
    ClassType as _, DefinedClass as _, MainThreadMarker, MainThreadOnly, Message as _,
    define_class, ffi, msg_send, sel,
};
use objc2_app_kit::{
    NSApplication, NSAutoresizingMaskOptions, NSEvent, NSEventMask, NSEventModifierFlags,
    NSEventType, NSSelectionDirection, NSView, NSWindow, NSWorkspace,
};
use objc2_foundation::{
    NSArray, NSObjectProtocol as _, NSOperatingSystemVersion, NSProcessInfo, NSString, NSURL,
};
use objc2_web_kit::{WKAudiovisualMediaTypes, WKWebViewConfiguration, WKWebsiteDataStore};
use std::ptr::NonNull;
use std::rc::Rc;
use wry::{
    WebViewBuilder, WebViewBuilderExtDarwin as _, WebViewBuilderExtMacos as _,
    WebViewExtMacOS as _, WryWebView,
};

/// Hands a link to the program the system has for it. egui would give all of
/// them to the web browser, mail addresses included.
pub fn open_url(_: &egui::Context, url: &str) {
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

/// WebKit reads the shadow trees that hold the mails since macOS 13.3. Before
/// that a page would be empty.
pub fn shows_pages() -> bool {
    NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(NSOperatingSystemVersion {
        majorVersion: 13,
        minorVersion: 3,
        patchVersion: 0,
    })
}

/// WebKit calls a page that is given as text like this.
pub fn is_own_page(url: &str) -> bool {
    url == "about:blank"
}

pub fn configure(
    builder: WebViewBuilder<'_>,
    on_lost_page: impl Fn() + 'static,
) -> wry::Result<WebViewBuilder<'_>> {
    let mtm = MainThreadMarker::new().ok_or(wry::Error::NotMainThread)?;
    // wry's own switch against autoplay does nothing here, and with a
    // configuration of ours it leaves the private session to us as well.
    // SAFETY: constructors and setters without conditions.
    let configuration = unsafe {
        let configuration = WKWebViewConfiguration::new(mtm);
        configuration.setWebsiteDataStore(&WKWebsiteDataStore::nonPersistentDataStore(mtm));
        configuration.setMediaTypesRequiringUserActionForPlayback(WKAudiovisualMediaTypes::All);
        configuration
    };
    Ok(builder
        .with_webview_configuration(configuration)
        .with_allow_link_preview(false)
        .with_on_web_content_process_terminate_handler(on_lost_page))
}

/// Fits the new view into the window of winit.
pub fn attach(view: &wry::WebView, reports: &Rc<Reports>) -> wry::Result<EventMonitor> {
    // In a live resize egui is a frame behind. wry pins the page to the wrong
    // edge meanwhile, because the view of winit counts from the top.
    view.webview().setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
    make_accessible(view);
    let mtm = MainThreadMarker::new().ok_or(wry::Error::NotMainThread)?;
    Edge::put_around(&view.webview(), Rc::clone(reports), mtm);
    Ok(EventMonitor::new(view, Rc::clone(reports)))
}

define_class!(
    /// An empty view before, after and below the page. WebKit gives the keyboard
    /// to the next view of the window when Tab goes past the last link, and to
    /// the one before when Shift+Tab goes past the first.
    // SAFETY: NSView has no rules for its subclasses that this one breaks.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Rc<Reports>]
    struct Edge;

    impl Edge {
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            let direction = self.window().map(|it| it.keyViewSelectionDirection());
            let is_back = direction == Some(NSSelectionDirection::SelectingPrevious);
            self.ivars().walk_out(if is_back {
                FocusDirection::Previous
            } else {
                FocusDirection::Next
            });
            true
        }

        /// WebKit passes on what it has no use for, such as an arrow at the end
        /// of the page. Without this egui would use it for something else.
        #[unsafe(method(keyDown:))]
        fn key_down(&self, event: &NSEvent) {
            // Until egui has the keyboard back, what is typed goes up to it
            if has_focus(self) {
                // SAFETY: the method of the superclass, with its argument.
                unsafe { msg_send![super(self), keyDown: event] }
            }
        }
    }
);

impl Edge {
    fn put_around(page: &WryWebView, reports: Rc<Reports>, mtm: MainThreadMarker) {
        // SAFETY: the plain initialiser of a view. The links between the views
        // do not keep them alive, but the view of winit does, and it holds both
        // as long as the window is there.
        unsafe {
            let Some(below) = page.superview() else {
                return;
            };
            let edge = Edge::alloc(mtm).set_ivars(reports);
            let edge: Retained<Edge> = msg_send![super(edge), init];
            below.addSubview(&edge);
            page.setNextKeyView(Some(&edge));
            edge.setNextKeyView(Some(page));
            page.setNextResponder(Some(&edge));
        }
    }
}

/// Looks at the events of the app before its windows get them.
pub struct EventMonitor(Option<Retained<AnyObject>>);

impl EventMonitor {
    fn new(view: &wry::WebView, reports: Rc<Reports>) -> EventMonitor {
        let page = view.webview();
        let handler = RcBlock::new(move |event: NonNull<NSEvent>| {
            // SAFETY: AppKit passes a live event.
            let is_handled = match unsafe { event.as_ref() } {
                event if event.r#type() == NSEventType::KeyDown => take_key(&page, event, &reports),
                event if event.r#type() == NSEventType::MouseMoved => {
                    choose_cursor(&page, event);
                    false
                }
                event => {
                    if is_over(&page, event) {
                        reports.walk_in();
                    }
                    false
                }
            };
            if is_handled {
                std::ptr::null_mut()
            } else {
                event.as_ptr()
            }
        });
        let mask = NSEventMask::KeyDown | NSEventMask::MouseMoved | NSEventMask::LeftMouseDown;
        // SAFETY: the handler gives back the event it got or null.
        EventMonitor(unsafe {
            NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &handler)
        })
    }
}

impl Drop for EventMonitor {
    fn drop(&mut self) {
        if let Some(monitor) = self.0.take() {
            // SAFETY: it came from `addLocalMonitorForEventsMatchingMask`.
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
    }
}

/// Return, Tab, Space, Home, Page Up, End, Page Down and the arrows: they
/// scroll the page, select in it and walk along its links.
const PAGE_KEYS: [u16; 11] = [36, 48, 49, 115, 116, 119, 121, 123, 124, 125, 126];

pub type KeyPress = Retained<NSEvent>;

/// Presses the key once more, in the page.
pub fn press(view: &wry::WebView, key: &KeyPress) {
    let page = view.webview();
    if has_focus(&page) {
        page.keyDown(key);
    }
}

/// Runs a shortcut of the page, or lets the key go its way.
///
/// wry keeps shortcuts away from a child view, for the sake of the menu, and
/// winit's menu has no Copy. It must not get one: AppKit then keeps Cmd+C and
/// Cmd+V from the text fields of egui. WebKit also swallows what it has no use
/// for, Escape for one, so any other key goes to egui, and the page is without
/// the keyboard until the next frame.
fn take_key(page: &WryWebView, event: &NSEvent, reports: &Reports) -> bool {
    let is_for_page = PAGE_KEYS.contains(&event.keyCode());
    if !has_focus(page) {
        let missed = (is_for_page && !page.isHidden()).then(|| event.retain());
        reports.missed_key.set(missed);
        return false;
    }
    let modifiers = event.modifierFlags()
        & (NSEventModifierFlags::Command
            | NSEventModifierFlags::Control
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Shift);
    let characters = event.characters().map(|keys| keys.to_string());
    let action = match characters.as_deref() {
        _ if modifiers != NSEventModifierFlags::Command => None,
        Some("c") => Some(sel!(copy:)),
        Some("a") => Some(sel!(selectAll:)),
        _ => None,
    };
    if let (Some(action), Some(mtm)) = (action, MainThreadMarker::new()) {
        // SAFETY: a web view answers to both actions.
        return unsafe {
            NSApplication::sharedApplication(mtm).sendAction_to_from(action, Some(page), None)
        };
    }
    if !is_for_page {
        // SAFETY: the view is alive.
        let below = unsafe { page.superview() };
        if let (Some(window), Some(below)) = (page.window(), below) {
            window.makeFirstResponder(Some(&below));
            reports.hand_on_key();
        }
    }
    false
}

fn has_focus(view: &NSView) -> bool {
    view.window()
        .and_then(|window| window.firstResponder())
        .is_some_and(|responder| std::ptr::addr_eq(&*responder, view))
}

/// Whether a mouse event of this window lies over the page.
fn is_over(page: &WryWebView, event: &NSEvent) -> bool {
    let window = page.window().map(|window| window.windowNumber());
    if window != Some(event.windowNumber()) || page.isHidden() {
        return false;
    }
    let at = page.convertPoint_fromView(event.locationInWindow(), None);
    page.mouse_inRect(at, page.bounds())
}

/// The view of winit covers the whole window with one cursor, and WebKit sets
/// none (a hand over a link) while such a rectangle is in force. Turning the
/// rectangles off does not end the current one, invalidating it does.
fn choose_cursor(page: &WryWebView, event: &NSEvent) {
    // SAFETY: the view is alive.
    let (Some(window), Some(below)) = (page.window(), unsafe { page.superview() }) else {
        return;
    };
    if event.windowNumber() != window.windowNumber() {
        return;
    }
    let is_over_page = is_over(page, event);
    if is_over_page != window.areCursorRectsEnabled() {
        return;
    }
    if is_over_page {
        window.disableCursorRects();
    } else {
        window.enableCursorRects();
    }
    window.invalidateCursorRectsForView(&below);
}

/// Lets assistive technology find the page. AccessKit answers for the view of
/// winit and knows nothing of a view on top of it, so the window names the
/// page after its own children. It does so when asked, not ahead of time:
/// reading the children wakes AccessKit, which then works in every frame.
fn make_accessible(view: &wry::WebView) {
    extern "C-unwind" fn children(window: &NSWindow, _: Sel) -> *mut NSArray {
        // SAFETY: the method exists on every window and returns an array.
        let own: Option<Retained<NSArray>> =
            unsafe { msg_send![super(window, NSWindow::class()), accessibilityChildren] };
        let mut children = own.map_or_else(Vec::new, |own| own.to_vec());
        let pages = window.contentView().map(|content| content.subviews());
        for view in pages.iter().flatten() {
            if !view.isHidden() && view.isKindOfClass(WryWebView::class()) {
                children.push(view.into());
            }
        }
        Retained::autorelease_return(NSArray::from_retained_slice(&children))
    }

    type Children = extern "C-unwind" fn(&'static NSWindow, Sel) -> *mut NSArray;
    let window: Retained<AnyObject> = view.ns_window().into();
    let class: *const AnyClass = window.class();
    // The method goes into winit's own class. A subclass, which is how
    // AccessKit treats the view, does not work here: AppKit aborts when a
    // window changes its class.
    // SAFETY: the types describe the function, which outlives the window.
    unsafe {
        let children = std::mem::transmute::<Children, Imp>(children);
        let name = sel!(accessibilityChildren);
        ffi::class_addMethod(class.cast_mut(), name, children, c"@@:".as_ptr());
    }
}
