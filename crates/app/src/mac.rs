//! What macOS needs beyond winit and egui: the Quit menu, the Option key and the double tap with two fingers.

use crate::navigation::TWO_FINGER_DOUBLE_TAP;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSEvent, NSEventMask, NSView, NSWindow};
use std::ptr::NonNull;
use std::sync::atomic::Ordering;
use winit::platform::macos::{OptionAsAlt, WindowExtMacOS};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// To call from the first frame on: does its work once.
pub fn set_up(window: &winit::window::Window, ctx: &egui::Context) {
    static DONE: std::sync::Once = std::sync::Once::new();
    DONE.call_once(|| {
        let Some(main_thread) = MainThreadMarker::new() else { return };
        if let Some(ns_window) = ns_window(window) {
            quit_by_closing(ns_window, main_thread);
        }
        watch_double_taps(ctx.clone());
    });
}

fn ns_window(window: &winit::window::Window) -> Option<Retained<NSWindow>> {
    let RawWindowHandle::AppKit(handle) = window.window_handle().ok()?.as_raw() else { return None };
    // SAFETY: winit's view, alive as long as `window`; the handle is only given on the main thread
    let view: &NSView = unsafe { handle.ns_view.cast().as_ref() };
    view.window()
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this class has no Drop
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Retained<NSWindow>]
    struct QuitTarget;

    impl QuitTarget {
        #[unsafe(method(closeMainWindow:))]
        fn close_main_window(&self, sender: Option<&AnyObject>) {
            self.ivars().performClose(sender);
        }
    }
);

/// winit's menu ends the process at once on Quit and Cmd+Q, and unsaved layers with it. Its item closes the main
/// window instead, which asks what to do with them.
fn quit_by_closing(ns_window: Retained<NSWindow>, main_thread: MainThreadMarker) {
    let Some(menu_bar) = NSApplication::sharedApplication(main_thread).mainMenu() else { return };
    let target = QuitTarget::alloc(main_thread).set_ivars(ns_window);
    // SAFETY: NSObject's init, on an object just allocated
    let target: Retained<QuitTarget> = unsafe { msg_send![super(target), init] };
    for app_menu in menu_bar.itemArray().iter().filter_map(|item| item.submenu()) {
        for item in app_menu.itemArray().iter().filter(|item| item.action() == Some(sel!(terminate:))) {
            // SAFETY: the target has this method, which takes the sender
            unsafe {
                item.setTarget(Some(&target));
                item.setAction(Some(sel!(closeMainWindow:)));
            }
        }
    }
    // a menu item does not keep its target alive, and the menu lasts as long as the program
    std::mem::forget(target);
}

/// winit receives the double tap with two fingers ("smart zoom"), but egui drops it.
fn watch_double_taps(ctx: egui::Context) {
    let on_event = RcBlock::new(move |event: NonNull<NSEvent>| {
        TWO_FINGER_DOUBLE_TAP.store(true, Ordering::Relaxed);
        ctx.request_repaint();
        event.as_ptr()
    });
    // SAFETY: the block returns the event it was given
    let monitor = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::SmartMagnify, &on_event) };
    // it watches as long as the program runs
    std::mem::forget(monitor);
}

/// While no text is typed, Option is a plain modifier: Option+Z is Z whatever the keyboard layout, not the "Â" it
/// writes. In a text field it keeps writing the characters that are only there with it ("[", "|", "~" in French).
pub fn use_option_as_modifier(window: &winit::window::Window, typing_text: bool) {
    let wanted = if typing_text { OptionAsAlt::None } else { OptionAsAlt::Both };
    if window.option_as_alt() != wanted {
        window.set_option_as_alt(wanted);
    }
}
