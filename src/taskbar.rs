use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowW, GetClassNameW, GetMessageW, IsWindowVisible, ShowWindow, MSG,
    SW_HIDE, SW_SHOW, WM_HOTKEY,
};
use windows_core::{w, BOOL};

static TASKBAR_HIDDEN: AtomicBool = AtomicBool::new(false);
const HOTKEY_ID_RESTORE_EXIT: i32 = 0xD0C1;

unsafe extern "system" fn toggle_secondary_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let show = lparam.0 != 0;
    let mut buf = [0u16; 128];
    let len = GetClassNameW(hwnd, &mut buf);
    if len > 0 {
        let cls = String::from_utf16_lossy(&buf[..len as usize]);
        if cls == "Shell_SecondaryTrayWnd" {
            let _ = ShowWindow(hwnd, if show { SW_SHOW } else { SW_HIDE });
        }
    }
    BOOL(1)
}

pub fn hide_windows_taskbar() {
    unsafe {
        if let Ok(hwnd) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !hwnd.is_invalid() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
        let _ = EnumWindows(Some(toggle_secondary_proc), LPARAM(0));
    }
    TASKBAR_HIDDEN.store(true, Ordering::SeqCst);
}

pub fn restore_windows_taskbar() {
    unsafe {
        if let Ok(hwnd) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !hwnd.is_invalid() {
                let _ = ShowWindow(hwnd, SW_SHOW);
            }
        }
        let _ = EnumWindows(Some(toggle_secondary_proc), LPARAM(1));
    }
    TASKBAR_HIDDEN.store(false, Ordering::SeqCst);
}

pub fn is_taskbar_hidden() -> bool {
    TASKBAR_HIDDEN.load(Ordering::SeqCst)
}

unsafe extern "system" fn hide_secondary_if_visible_proc(hwnd: HWND, _lparam: LPARAM) -> BOOL {
    let mut buf = [0u16; 128];
    let len = GetClassNameW(hwnd, &mut buf);
    if len > 0 {
        let cls = String::from_utf16_lossy(&buf[..len as usize]);
        if cls == "Shell_SecondaryTrayWnd" && IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    BOOL(1)
}

/// Re-hides `Shell_TrayWnd` / `Shell_SecondaryTrayWnd` only if Windows showed them again
/// (e.g. after monitor DPMS wake or Explorer restart), avoiding unnecessary flicker.
pub fn ensure_hidden_if_visible() {
    unsafe {
        if let Ok(hwnd) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !hwnd.is_invalid() && IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
        let _ = EnumWindows(Some(hide_secondary_if_visible_proc), LPARAM(0));
    }
}

/// Registers global emergency hotkey `Ctrl + Alt + Shift + Q` on a dedicated Win32 message thread.
/// Works even if WebView2 hangs: immediately restores Windows taskbar and exits the process.
pub fn spawn_emergency_hotkey_thread() {
    std::thread::spawn(|| unsafe {
        let mods = MOD_CONTROL | MOD_ALT | MOD_SHIFT;
        let vk_q: u32 = 0x51; // 'Q'
        if RegisterHotKey(None, HOTKEY_ID_RESTORE_EXIT, mods, vk_q).is_err() {
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_HOTKEY && msg.wParam.0 as i32 == HOTKEY_ID_RESTORE_EXIT {
                crate::win_key::uninstall_hook();
                restore_windows_taskbar();
                let _ = UnregisterHotKey(None, HOTKEY_ID_RESTORE_EXIT);
                std::process::exit(0);
            }
        }
        let _ = UnregisterHotKey(None, HOTKEY_ID_RESTORE_EXIT);
    });
}
