//! Subscribe on the UI thread that owns the main HWND.
use std::cell::OnceCell;
use tauri::{AppHandle, Manager, WebviewWindow};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::RemoteDesktop::{
        WTSRegisterSessionNotification, WTSUnRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
    },
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{WM_NCDESTROY, WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK},
    },
};

thread_local! {
    static APP: OnceCell<AppHandle> = const { OnceCell::new() };
}

pub fn listen(window: &WebviewWindow) -> bool {
    let Ok(handle) = window.hwnd() else {
        return false;
    };
    let hwnd = handle.0;
    APP.with(|app| {
        app.get_or_init(|| window.app_handle().clone());
    });
    // SAFETY: setup runs on the window thread. The callback holds no pointer to
    // Rust data and unregisters itself before the window is destroyed.
    unsafe {
        if SetWindowSubclass(hwnd, Some(on_message), 1, 0) == 0 {
            return false;
        }
        if WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) == 0 {
            RemoveWindowSubclass(hwnd, Some(on_message), 1);
            return false;
        }
    }
    true
}

unsafe extern "system" fn on_message(
    hwnd: HWND,
    message: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    if message == WM_WTSSESSION_CHANGE && w == WTS_SESSION_LOCK as usize {
        // Let the editor flush its last keystrokes before closing the store.
        APP.with(|cell| {
            if let Some(app) = cell.get() {
                crate::desktop::request_session_lock(app);
            }
        });
    } else if message == WM_NCDESTROY {
        WTSUnRegisterSessionNotification(hwnd);
        RemoveWindowSubclass(hwnd, Some(on_message), id);
    }
    DefSubclassProc(hwnd, message, w, l)
}
