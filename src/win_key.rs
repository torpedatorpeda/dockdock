use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::OnceLock;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN,
    VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx,
    HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

const DOCKDOCK_MAGIC: usize = 0xD0C4_D0C4;

static INTERCEPT_ENABLED: AtomicBool = AtomicBool::new(false);
/// True while a `Win` key-down was swallowed and not yet forwarded to Windows.
static WIN_PENDING_DOWN: AtomicBool = AtomicBool::new(false);
/// True while Windows currently sees `ACTIVE_WIN_VK` as pressed.
static WIN_FORWARDED: AtomicBool = AtomicBool::new(false);
static ACTIVE_WIN_VK: AtomicU32 = AtomicU32::new(0);
static ACTIVE_WIN_SCAN: AtomicU32 = AtomicU32::new(0);
static UNHOOK_HANDLE: AtomicIsize = AtomicIsize::new(0);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static HOOK_INSTALLED: AtomicBool = AtomicBool::new(false);
static TAP_TX: OnceLock<SyncSender<()>> = OnceLock::new();

fn key_is_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { (GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000) != 0 }
}

fn make_kbd_input(vk: u32, scan: u32, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk as u16),
                wScan: scan as u16,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: DOCKDOCK_MAGIC,
            },
        },
    }
}

fn send_win_release(win_vk: u32, scan_code: u32) {
    let inputs = [make_kbd_input(
        win_vk,
        scan_code,
        KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY,
    )];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Atomically emits `[ACTIVE_WIN_VK DOWN, <other_key> DOWN]` so Windows always processes `Win`
/// strictly before the combo key (preserving `Win+E`, `Win+R`, `Win+D`, `Win+L`, `Win+Shift+S`, etc.).
fn send_win_plus_key(win_vk: u32, win_scan: u32, key_vk: u32, key_scan: u32, key_extended: bool) {
    let key_flags = if key_extended {
        KEYEVENTF_EXTENDEDKEY
    } else {
        KEYBD_EVENT_FLAGS(0)
    };
    let inputs = [
        make_kbd_input(win_vk, win_scan, KEYEVENTF_EXTENDEDKEY),
        make_kbd_input(key_vk, key_scan, key_flags),
    ];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn clear_state() {
    WIN_PENDING_DOWN.store(false, Ordering::Release);
    WIN_FORWARDED.store(false, Ordering::Release);
    ACTIVE_WIN_VK.store(0, Ordering::Release);
    ACTIVE_WIN_SCAN.store(0, Ordering::Release);
}

unsafe extern "system" fn low_level_keyboard_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code < 0 || !INTERCEPT_ENABLED.load(Ordering::Acquire) {
        if n_code >= 0 {
            if WIN_FORWARDED.swap(false, Ordering::AcqRel) {
                let vk = ACTIVE_WIN_VK.load(Ordering::Acquire);
                let scan = ACTIVE_WIN_SCAN.load(Ordering::Acquire);
                if vk != 0 {
                    send_win_release(vk, scan);
                }
            }
            clear_state();
        }
        return CallNextHookEx(None, n_code, w_param, l_param);
    }

    let kb = &*(l_param.0 as *const KBDLLHOOKSTRUCT);
    if kb.dwExtraInfo == DOCKDOCK_MAGIC {
        return CallNextHookEx(None, n_code, w_param, l_param);
    }

    let msg = w_param.0 as u32;
    let vk = kb.vkCode;
    let is_win = vk == VK_LWIN.0 as u32 || vk == VK_RWIN.0 as u32;
    let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

    if is_win && is_down {
        let pending = WIN_PENDING_DOWN.load(Ordering::Acquire);
        let forwarded = WIN_FORWARDED.load(Ordering::Acquire);

        if pending && !forwarded {
            // Swallow key-repeat of the pending Win key so StartMenuExperienceHost never sees it.
            if ACTIVE_WIN_VK.load(Ordering::Acquire) == vk {
                return LRESULT(1);
            }
            // Both Win keys pressed: forward both cleanly.
            let prev_vk = ACTIVE_WIN_VK.load(Ordering::Acquire);
            let prev_scan = ACTIVE_WIN_SCAN.load(Ordering::Acquire);
            WIN_PENDING_DOWN.store(false, Ordering::Release);
            WIN_FORWARDED.store(true, Ordering::Release);
            ACTIVE_WIN_VK.store(vk, Ordering::Release);
            ACTIVE_WIN_SCAN.store(kb.scanCode, Ordering::Release);
            send_win_plus_key(prev_vk, prev_scan, vk, kb.scanCode, true);
            return LRESULT(1);
        }

        if forwarded {
            // If Win is physically up (e.g. missed keyup after Win+L lock screen), treat as fresh press.
            let prev_vk = ACTIVE_WIN_VK.load(Ordering::Acquire);
            if prev_vk == vk && key_is_down(VIRTUAL_KEY(vk as u16)) {
                return CallNextHookEx(None, n_code, w_param, l_param);
            }
            WIN_FORWARDED.store(false, Ordering::Release);
        }

        // If Ctrl/Alt/Shift is already held (e.g. Ctrl+Win+Arrows, Shift+Win+S), pass straight through.
        let other_mod = key_is_down(VK_CONTROL) || key_is_down(VK_MENU) || key_is_down(VK_SHIFT);
        ACTIVE_WIN_VK.store(vk, Ordering::Release);
        ACTIVE_WIN_SCAN.store(kb.scanCode, Ordering::Release);
        if other_mod {
            WIN_PENDING_DOWN.store(false, Ordering::Release);
            WIN_FORWARDED.store(true, Ordering::Release);
            return CallNextHookEx(None, n_code, w_param, l_param);
        }

        // Swallow standalone Win key-down completely (Open-Shell / StartAllBack strategy).
        WIN_PENDING_DOWN.store(true, Ordering::Release);
        WIN_FORWARDED.store(false, Ordering::Release);
        return LRESULT(1);
    }

    if !is_win && is_down && WIN_PENDING_DOWN.load(Ordering::Acquire) {
        let win_vk = ACTIVE_WIN_VK.load(Ordering::Acquire);
        let win_scan = ACTIVE_WIN_SCAN.load(Ordering::Acquire);
        WIN_PENDING_DOWN.store(false, Ordering::Release);
        WIN_FORWARDED.store(true, Ordering::Release);
        let ext = (kb.flags.0 & LLKHF_EXTENDED.0) != 0;
        send_win_plus_key(win_vk, win_scan, vk, kb.scanCode, ext);
        return LRESULT(1);
    }

    if is_win && is_up {
        let was_pending = WIN_PENDING_DOWN.swap(false, Ordering::AcqRel);
        let was_forwarded = WIN_FORWARDED.swap(false, Ordering::AcqRel);
        ACTIVE_WIN_VK.store(0, Ordering::Release);
        ACTIVE_WIN_SCAN.store(0, Ordering::Release);

        if was_forwarded {
            // Windows already saw Win down; let real Win up propagate so it never sticks.
            return CallNextHookEx(None, n_code, w_param, l_param);
        }
        if was_pending {
            // Windows never saw Win down or up: 0% chance of native Start menu opening.
            if let Some(tx) = TAP_TX.get() {
                let _ = tx.try_send(());
            }
            return LRESULT(1);
        }
        return CallNextHookEx(None, n_code, w_param, l_param);
    }

    CallNextHookEx(None, n_code, w_param, l_param)
}

/// Starts the `WH_KEYBOARD_LL` hook thread and dispatches standalone `Win` taps to `on_tap`
/// on a separate worker thread so the low-level keyboard hook never blocks.
pub fn spawn_hook_thread<F>(enabled: bool, on_tap: F)
where
    F: Fn() + Send + 'static,
{
    INTERCEPT_ENABLED.store(enabled, Ordering::Release);
    if HOOK_INSTALLED.swap(true, Ordering::AcqRel) {
        return;
    }

    let (tx, rx) = mpsc::sync_channel::<()>(8);
    let _ = TAP_TX.set(tx);

    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            if INTERCEPT_ENABLED.load(Ordering::Acquire) {
                on_tap();
            }
        }
    });

    std::thread::spawn(|| unsafe {
        let tid = GetCurrentThreadId();
        HOOK_THREAD_ID.store(tid, Ordering::Release);

        let Ok(hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), None, 0)
        else {
            HOOK_THREAD_ID.store(0, Ordering::Release);
            HOOK_INSTALLED.store(false, Ordering::Release);
            return;
        };
        UNHOOK_HANDLE.store(hook.0 as isize, Ordering::Release);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {}

        let raw = UNHOOK_HANDLE.swap(0, Ordering::AcqRel);
        if raw != 0 {
            let _ = UnhookWindowsHookEx(HHOOK(raw as *mut _));
        }
        HOOK_THREAD_ID.store(0, Ordering::Release);
        HOOK_INSTALLED.store(false, Ordering::Release);
    });
}

pub fn set_enabled(enabled: bool) {
    INTERCEPT_ENABLED.store(enabled, Ordering::Release);
    if !enabled {
        if WIN_FORWARDED.swap(false, Ordering::AcqRel) {
            let vk = ACTIVE_WIN_VK.load(Ordering::Acquire);
            let scan = ACTIVE_WIN_SCAN.load(Ordering::Acquire);
            if vk != 0 {
                send_win_release(vk, scan);
            }
        }
        clear_state();
    }
}

/// Immediately removes the low-level keyboard hook and stops its message thread.
/// Safe to invoke from panic hooks, emergency hotkey threads, and shutdown handlers.
pub fn uninstall_hook() {
    INTERCEPT_ENABLED.store(false, Ordering::Release);
    if WIN_FORWARDED.swap(false, Ordering::AcqRel) {
        let vk = ACTIVE_WIN_VK.load(Ordering::Acquire);
        let scan = ACTIVE_WIN_SCAN.load(Ordering::Acquire);
        if vk != 0 {
            send_win_release(vk, scan);
        }
    }
    clear_state();
    let raw = UNHOOK_HANDLE.swap(0, Ordering::AcqRel);
    if raw != 0 {
        unsafe {
            let _ = UnhookWindowsHookEx(HHOOK(raw as *mut _));
        }
    }
    let tid = HOOK_THREAD_ID.swap(0, Ordering::AcqRel);
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}
