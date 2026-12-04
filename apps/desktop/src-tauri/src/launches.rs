//! Hearing when apps launch or come back from being hidden, so a session can close or hide
//! them straight away instead of checking on a timer. macOS announces both. Windows announces
//! when a window appears or comes back from being minimized, which is when an app launches or
//! is brought back, so it's heard then too; an app that starts in the notification area with
//! no window is found by a slower check. Linux has no way for an ordinary program to hear about
//! new processes, so there the session checks every few seconds instead (`POLL_EVERY_MS`). Also
//! hearing when the computer wakes from sleep, so sync's live connection comes back straight
//! away (sync/live.rs).
//!
//! The calls to macOS and Windows here are `unsafe`: the compiler can't check the promises
//! their APIs ask for, so each one is written down where it's kept.

use std::sync::Arc;

use tokio::sync::Notify;

/// How often a session checks for apps and browsers where launches can't be heard. None
/// where they can.
#[cfg(target_os = "macos")]
pub const POLL_EVERY_MS: Option<i64> = None;
/// Only for apps that start with no window; the rest are heard.
#[cfg(windows)]
pub const POLL_EVERY_MS: Option<i64> = Some(30_000);
#[cfg(not(any(target_os = "macos", windows)))]
pub const POLL_EVERY_MS: Option<i64> = Some(10_000);

/// Wakes `wake` whenever an app launches or is unhidden, for as long as the app runs.
#[cfg(target_os = "macos")]
pub fn listen(wake: Arc<Notify>) {
    use block2::RcBlock;
    use objc2_app_kit::{
        NSWorkspace, NSWorkspaceDidLaunchApplicationNotification, NSWorkspaceDidUnhideApplicationNotification,
    };

    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: these are constants defined by AppKit, which is always loaded in a macOS app.
    // Rust can't see that something outside Rust has set them up, so reading them is unsafe.
    let names = unsafe {
        [
            NSWorkspaceDidLaunchApplicationNotification,
            NSWorkspaceDidUnhideApplicationNotification,
        ]
    };
    for name in names {
        let wake = Arc::clone(&wake);
        // Only wakes the session's watch; the work happens there, not on the main thread.
        let block = RcBlock::new(move |_| wake.notify_one());
        // SAFETY: Apple's three promises for this call:
        // - `object` is the right type: it's None, for notifications from every app.
        // - The queue's threading rules: it's None, so the block runs on the thread that posts
        //   the notification (the main thread, for these).
        // - The block can be sent to another thread: it only holds an `Arc<Notify>`, which
        //   is made to be shared between threads. Keep it that way; anything else captured
        //   here must be `Send + Sync` too.
        let observer = unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &block) };
        // The observer lasts as long as the app, so it's never removed: the token that would
        // remove it is deliberately kept forever.
        std::mem::forget(observer);
    }
}

/// Calls `woke` whenever the computer wakes from sleep, for as long as the app runs.
#[cfg(target_os = "macos")]
pub fn on_wake(woke: impl Fn() + Send + Sync + 'static) {
    use block2::RcBlock;
    use objc2_app_kit::{NSWorkspace, NSWorkspaceDidWakeNotification};

    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: a constant defined by AppKit, as in `listen`.
    let name = unsafe { NSWorkspaceDidWakeNotification };
    let block = RcBlock::new(move |_| woke());
    // SAFETY: as in `listen`: `object` and the queue are None, and the block holds only what
    // `woke` captures, which must be `Send + Sync` (the bound above keeps it so).
    let observer = unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &block) };
    // Kept forever, as in `listen`.
    std::mem::forget(observer);
}

/// Elsewhere, the live connection notices it's gone after a while instead.
#[cfg(not(any(target_os = "macos", windows)))]
pub fn on_wake(_woke: impl Fn() + Send + Sync + 'static) {}

/// Elsewhere, sessions check on a timer instead (`POLL_EVERY_MS`).
#[cfg(not(any(target_os = "macos", windows)))]
pub fn listen(_wake: Arc<Notify>) {}

/// Wakes `wake` whenever a window appears or is brought back from being minimized, for as long
/// as the app runs. Windows hands these to a thread that waits for its messages, so they get a
/// thread of their own.
#[cfg(windows)]
pub fn listen(wake: Arc<Notify>) {
    use windows_sys::Win32::UI::Accessibility::SetWinEventHook;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, EVENT_OBJECT_SHOW, EVENT_SYSTEM_MINIMIZEEND, GetMessageW, MSG, TranslateMessage,
        WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
    };

    if WAKE.set(wake).is_err() {
        return;
    }
    let started = std::thread::Builder::new().name("window events".into()).spawn(|| {
        for event in [EVENT_OBJECT_SHOW, EVENT_SYSTEM_MINIMIZEEND] {
            // SAFETY: `heard` matches the callback Windows asks for, and only reads the window
            // it's handed. Hooked out of context, it runs on this thread while it waits for
            // messages below, never inside another program. Seiza's own windows are skipped.
            unsafe {
                SetWinEventHook(
                    event,
                    event,
                    std::ptr::null_mut(),
                    Some(heard),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                )
            };
        }
        // The hooks last as long as this thread waits for messages, which is as long as the app runs.
        // SAFETY: an all-zero MSG is a valid empty one for GetMessageW to write into.
        let mut message: MSG = unsafe { std::mem::zeroed() };
        // SAFETY: `message` is valid to write into, and each one is passed on as Windows gave it.
        while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    });
    if let Err(error) = started {
        eprintln!("Seiza: couldn't listen for windows: {error}");
    }
}

/// The session's watch, for `heard`, which Windows calls with nothing of Seiza's.
#[cfg(windows)]
static WAKE: std::sync::OnceLock<Arc<Notify>> = std::sync::OnceLock::new();

/// Wakes the session's watch for an app's own window: a top-level one that belongs to no other
/// window. Menus, tooltips and the like are left out, so opening a menu doesn't wake it.
#[cfg(windows)]
unsafe extern "system" fn heard(
    _hook: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK,
    _event: u32,
    window: windows_sys::Win32::Foundation::HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CHILDID_SELF, GA_ROOT, GW_OWNER, GWL_EXSTYLE, GetAncestor, GetWindow, GetWindowLongW, OBJID_WINDOW,
        WS_EX_TOOLWINDOW,
    };

    if object != OBJID_WINDOW || child != CHILDID_SELF as i32 || window.is_null() {
        return;
    }
    // SAFETY: each only reads the window's state; a window that's gone reads as not an app's.
    let own_window = unsafe {
        GetAncestor(window, GA_ROOT) == window
            && GetWindow(window, GW_OWNER).is_null()
            && (GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW) == 0
    };
    if own_window && let Some(wake) = WAKE.get() {
        wake.notify_one();
    }
}

/// Calls `woke` whenever the computer wakes from sleep, for as long as the app runs.
#[cfg(windows)]
pub fn on_wake(woke: impl Fn() + Send + Sync + 'static) {
    use windows_sys::Win32::System::Power::{
        DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, PowerRegisterSuspendResumeNotification,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::DEVICE_NOTIFY_CALLBACK;

    unsafe extern "system" fn changed(
        context: *const std::ffi::c_void,
        kind: u32,
        _setting: *const std::ffi::c_void,
    ) -> u32 {
        use windows_sys::Win32::UI::WindowsAndMessaging::PBT_APMRESUMEAUTOMATIC;
        if kind == PBT_APMRESUMEAUTOMATIC {
            // SAFETY: `context` is the callback leaked below, which lives as long as the app.
            let woke = unsafe { &*(context as *const Box<dyn Fn() + Send + Sync>) };
            woke();
        }
        0
    }

    // Kept for as long as the app runs, like the registration, so they're deliberately leaked.
    let woke: Box<Box<dyn Fn() + Send + Sync>> = Box::new(Box::new(woke));
    let parameters = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
        Callback: Some(changed),
        Context: Box::into_raw(woke).cast(),
    }));
    let mut registration = std::ptr::null_mut();
    // SAFETY: `parameters` and the callback it points to live as long as the app, and
    // `changed` only calls `woke`, which is `Send + Sync` so it can run on Windows' thread.
    let registered = unsafe {
        PowerRegisterSuspendResumeNotification(
            DEVICE_NOTIFY_CALLBACK,
            (parameters as *mut DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS).cast(),
            &mut registration,
        )
    };
    if registered != 0 {
        eprintln!("Seiza: couldn't listen for waking from sleep ({registered})");
    }
}
