use crate::apps::get_known_folder_path;
use crate::icons::{get_icon_for_path, hicon_to_png_data_uri};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, EnumWindows, GetClassNameW, GetForegroundWindow, GetWindow, GetWindowLongW,
    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    PostMessageW, SendMessageTimeoutW, SetForegroundWindow, ShowWindow, GWL_EXSTYLE, GW_OWNER,
    HICON, ICON_BIG, ICON_SMALL, ICON_SMALL2, SMTO_ABORTIFHUNG, SW_MINIMIZE, SW_RESTORE, SW_SHOW,
    WM_CLOSE, WM_GETICON, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};
use windows_core::{BOOL, GUID, PWSTR};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
use winreg::RegKey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunningWindow {
    pub hwnd: isize,
    pub pid: u32,
    pub title: String,
    pub app_name: String,
    pub exe_path: String,
    pub exe_name: String,
    pub is_minimized: bool,
    pub is_foreground: bool,
    #[serde(default)]
    pub is_tray_only: bool,
    pub icon: Option<String>,
}

const MAX_HWND_ICON_CACHE: usize = 256;

fn hwnd_icon_cache() -> &'static Mutex<HashMap<isize, (u32, String)>> {
    static CACHE: OnceLock<Mutex<HashMap<isize, (u32, String)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn get_window_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, &mut buf);
        if copied <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

fn get_class_name(hwnd: HWND) -> String {
    unsafe {
        let mut buf = [0u16; 256];
        let len = GetClassNameW(hwnd, &mut buf);
        if len <= 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

fn is_cloaked(hwnd: HWND) -> bool {
    unsafe {
        let mut cloaked: u32 = 0;
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut _ as *mut _,
            std::mem::size_of::<u32>() as u32,
        );
        hr.is_ok() && cloaked != 0
    }
}

fn get_process_exe_path(pid: u32) -> String {
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(handle);
        if ok && size > 0 {
            String::from_utf16_lossy(&buf[..size as usize])
        } else {
            String::new()
        }
    }
}

fn get_window_hicon_png(hwnd: HWND, pid: u32, exe_path: &str) -> Option<String> {
    if !exe_path.is_empty() {
        if let Some(icon) = get_icon_for_path(exe_path) {
            return Some(icon);
        }
    }
    let key = hwnd.0 as isize;
    if let Ok(cache) = hwnd_icon_cache().lock() {
        if let Some((cached_pid, hit)) = cache.get(&key) {
            if *cached_pid == pid {
                return Some(hit.clone());
            }
        }
    }

    unsafe {
        for flag in [ICON_BIG, ICON_SMALL2, ICON_SMALL] {
            let mut result: usize = 0;
            let _ = SendMessageTimeoutW(
                hwnd,
                WM_GETICON,
                WPARAM(flag as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                80,
                Some(&mut result),
            );
            if result != 0 {
                let hicon = HICON(result as *mut _);
                if let Some(uri) = hicon_to_png_data_uri(hicon, 48, false) {
                    if let Ok(mut cache) = hwnd_icon_cache().lock() {
                        if cache.len() >= MAX_HWND_ICON_CACHE && !cache.contains_key(&key) {
                            cache.clear();
                        }
                        cache.insert(key, (pid, uri.clone()));
                    }
                    return Some(uri);
                }
            }
        }
    }
    None
}

fn friendly_app_name(exe_name: &str, title: &str) -> String {
    let lower = exe_name.to_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    match stem {
        "arke" => "Arke".to_string(),
        "zen" => "Zen Browser".to_string(),
        "chrome" => "Google Chrome".to_string(),
        "msedge" => "Microsoft Edge".to_string(),
        "firefox" => "Firefox".to_string(),
        "antigravity" => "Antigravity".to_string(),
        "telegram" => "Telegram".to_string(),
        "bb" => "bb".to_string(),
        "explorer" => {
            if title.is_empty() {
                "Проводник".to_string()
            } else {
                title.to_string()
            }
        }
        "codex" | "skydive" => "Codex".to_string(),
        "glassquota" => "GlassQuota".to_string(),
        "windowsterminal" => "Терминал".to_string(),
        "securityhealthsystray" => "Безопасность Windows".to_string(),
        "vgtray" => "Vanguard".to_string(),
        "nvcontainer" | "nvdisplay.container" | "nvidia share" | "nvidia overlay" | "nvidia app" => {
            "NVIDIA".to_string()
        }
        "applicationframehost" => title.to_string(),
        _ => {
            if !title.is_empty() && title.len() <= 42 {
                title.to_string()
            } else if !stem.is_empty() {
                let mut chars = stem.chars();
                match chars.next() {
                    Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                    None => title.to_string(),
                }
            } else {
                title.to_string()
            }
        }
    }
}

struct EnumState {
    self_pid: u32,
    fg_hwnd: isize,
    items: Vec<RunningWindow>,
}

unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam.0 as *mut EnumState);

    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    if is_cloaked(hwnd) {
        return BOOL(1);
    }

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 || pid == state.self_pid {
        return BOOL(1);
    }

    let class_name = get_class_name(hwnd);
    if matches!(
        class_name.as_str(),
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "DV2ControlHost"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
    ) {
        return BOOL(1);
    }

    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    let owner = GetWindow(hwnd, GW_OWNER).unwrap_or(HWND::default());
    let is_tool = (ex_style & WS_EX_TOOLWINDOW.0) != 0;
    let is_app = (ex_style & WS_EX_APPWINDOW.0) != 0;

    if is_tool && !is_app {
        return BOOL(1);
    }
    if !owner.is_invalid() && !is_app {
        return BOOL(1);
    }

    let title = get_window_text(hwnd).trim().to_string();
    if title.is_empty() || title == "Program Manager" {
        return BOOL(1);
    }

    let exe_path = get_process_exe_path(pid);
    let exe_name = Path::new(&exe_path)
        .file_name()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    // Skip invisible system hosts with generic names
    if matches!(
        exe_name.as_str(),
        "textinputhost.exe" | "searchhost.exe" | "startmenuexperiencehost.exe" | "shellexperiencehost.exe"
    ) {
        return BOOL(1);
    }

    let is_minimized = IsIconic(hwnd).as_bool();
    let is_foreground = (hwnd.0 as isize) == state.fg_hwnd;
    let app_name = friendly_app_name(&exe_name, &title);
    let icon = get_window_hicon_png(hwnd, pid, &exe_path);

    state.items.push(RunningWindow {
        hwnd: hwnd.0 as isize,
        pid,
        title,
        app_name,
        exe_path,
        exe_name,
        is_minimized,
        is_foreground,
        is_tray_only: false,
        icon,
    });

    BOOL(1)
}

static LAST_EXTERNAL_FG_HWND: AtomicIsize = AtomicIsize::new(0);

/// Tracks the last foreground window belonging to another process so clicking a dock icon
/// (which briefly focuses WebView2) still knows whether the target app was active and should minimize.
pub fn record_foreground_window() {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_invalid() {
            return;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid != 0 && pid != std::process::id() {
            LAST_EXTERNAL_FG_HWND.store(fg.0 as isize, Ordering::SeqCst);
        }
    }
}

pub fn last_external_foreground_hwnd() -> isize {
    LAST_EXTERNAL_FG_HWND.load(Ordering::SeqCst)
}

fn parse_guid(s: &str) -> Option<GUID> {
    if !s.is_ascii() || s.len() != 38 {
        return None;
    }
    let b = s.as_bytes();
    if b[0] != b'{' || b[9] != b'-' || b[14] != b'-' || b[19] != b'-' || b[24] != b'-' || b[37] != b'}' {
        return None;
    }
    let data1 = u32::from_str_radix(&s[1..9], 16).ok()?;
    let data2 = u16::from_str_radix(&s[10..14], 16).ok()?;
    let data3 = u16::from_str_radix(&s[15..19], 16).ok()?;
    let data4 = [
        u8::from_str_radix(&s[20..22], 16).ok()?,
        u8::from_str_radix(&s[22..24], 16).ok()?,
        u8::from_str_radix(&s[25..27], 16).ok()?,
        u8::from_str_radix(&s[27..29], 16).ok()?,
        u8::from_str_radix(&s[29..31], 16).ok()?,
        u8::from_str_radix(&s[31..33], 16).ok()?,
        u8::from_str_radix(&s[33..35], 16).ok()?,
        u8::from_str_radix(&s[35..37], 16).ok()?,
    ];
    Some(GUID::from_values(data1, data2, data3, data4))
}

fn expand_known_folder_path(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"');
    if trimmed.len() >= 38 && trimmed.is_char_boundary(38) {
        if let Some(guid) = parse_guid(&trimmed[..38]) {
            if let Some(base) = get_known_folder_path(&guid) {
                let tail = trimmed[38..].trim_start_matches(['\\', '/']);
                return if tail.is_empty() {
                    base.to_string_lossy().to_string()
                } else {
                    base.join(tail).to_string_lossy().to_string()
                };
            }
        }
    }
    trimmed.to_string()
}

fn snapshot_running_processes(
    self_pid: u32,
) -> (HashMap<String, (u32, String)>, HashMap<String, (u32, String)>) {
    let mut by_path: HashMap<String, (u32, String)> = HashMap::new();
    let mut by_exe: HashMap<String, (u32, String)> = HashMap::new();

    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return (by_path, by_exe);
        };
        let mut pe = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut pe).is_ok() {
            loop {
                let pid = pe.th32ProcessID;
                if pid > 4 && pid != self_pid {
                    let len = pe
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(pe.szExeFile.len());
                    let fallback_exe = String::from_utf16_lossy(&pe.szExeFile[..len]).to_lowercase();
                    let full_path = get_process_exe_path(pid);
                    if !full_path.is_empty() {
                        let lower_path = full_path.to_lowercase();
                        let exe_name = Path::new(&full_path)
                            .file_name()
                            .map(|s| s.to_string_lossy().to_lowercase())
                            .unwrap_or(fallback_exe.clone());
                        by_path.entry(lower_path).or_insert((pid, full_path.clone()));
                        if !exe_name.is_empty() {
                            by_exe.entry(exe_name).or_insert((pid, full_path));
                        }
                    } else if !fallback_exe.is_empty() {
                        by_exe
                            .entry(fallback_exe.clone())
                            .or_insert((pid, String::new()));
                    }
                }
                if Process32NextW(snap, &mut pe).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }

    (by_path, by_exe)
}

fn strip_version_and_status_tail(s: &str) -> String {
    let mut out = s.trim();
    for sep in [" — ", " – ", " - ", " | "] {
        if let Some((head, _)) = out.split_once(sep) {
            if !head.trim().is_empty() {
                out = head.trim();
            }
        }
    }
    // Strip trailing version tags like "PowerToys v0.103.3551" or "App v2.1"
    let lower = out.to_lowercase();
    if let Some(idx) = lower.rfind(" v") {
        let rest = &out[idx + 2..];
        if rest.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            let head = out[..idx].trim();
            if !head.is_empty() {
                out = head;
            }
        }
    }
    out.to_string()
}

fn normalize_tray_app_name(exe_name: &str, tooltip_line: &str) -> String {
    let exe_lower = exe_name.to_lowercase();
    let stem = exe_lower.strip_suffix(".exe").unwrap_or(&exe_lower);
    let tip_clean = strip_version_and_status_tail(tooltip_line);
    let tip_lower = tip_clean.to_lowercase();

    if stem.starts_with("nvcontainer")
        || stem.starts_with("nvdisplay")
        || stem.contains("nvidia")
        || tip_lower.contains("nvidia")
    {
        return "NVIDIA".to_string();
    }
    if stem == "securityhealthsystray" || tip_lower.contains("securityhealthsystray") {
        return "Безопасность Windows".to_string();
    }
    if stem == "vgtray" || tip_lower == "vgtray" {
        return "Vanguard".to_string();
    }
    if stem.starts_with("powertoys") || tip_lower.starts_with("powertoys") {
        return "PowerToys".to_string();
    }
    if stem == "steam" || tip_lower == "steam" || tip_lower.starts_with("steam ") {
        return "Steam".to_string();
    }
    if tip_lower.contains("poe overlay") || stem.contains("poeoverlay") || stem.contains("poe_overlay")
    {
        return "PoE Overlay".to_string();
    }

    if !tip_clean.is_empty() && tip_clean.chars().count() <= 40 {
        tip_clean
    } else {
        friendly_app_name(exe_name, "")
    }
}

fn collect_tray_only_apps(
    self_pid: u32,
    visible_exe_names: &HashSet<String>,
) -> Vec<RunningWindow> {
    let Ok(root) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags("Control Panel\\NotifyIconSettings", KEY_READ)
    else {
        return Vec::new();
    };

    let (by_path, by_exe) = snapshot_running_processes(self_pid);
    let mut seen_exe: HashSet<String> = visible_exe_names.clone();
    let mut seen_names: HashSet<String> = HashSet::new();
    let mut tray_items = Vec::new();

    for sub_name in root.enum_keys().flatten() {
        let Ok(sk) = root.open_subkey_with_flags(&sub_name, KEY_READ) else {
            continue;
        };
        let raw_exe: String = sk.get_value("ExecutablePath").unwrap_or_default();
        if raw_exe.trim().is_empty() {
            continue;
        }
        let expanded = expand_known_folder_path(&raw_exe);
        let expanded_lower = expanded.to_lowercase();
        let exe_name = Path::new(&expanded)
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if exe_name.is_empty() {
            continue;
        }
        if matches!(
            exe_name.as_str(),
            "dockdock.exe"
                | "explorer.exe"
                | "shellexperiencehost.exe"
                | "searchhost.exe"
                | "textinputhost.exe"
                | "startmenuexperiencehost.exe"
                | "applicationframehost.exe"
                | "runtimebroker.exe"
                | "sihost.exe"
                | "ctfmon.exe"
                | "taskhostw.exe"
                | "dllhost.exe"
                | "rundll32.exe"
                | "dwm.exe"
                | "winlogon.exe"
                | "csrss.exe"
                | "monotificationux.exe"
                | "officeclicktorun.exe"
                | "sdxhelper.exe"
                | "msedgewebview2.exe"
                | "consent.exe"
                | "smartscreen.exe"
                | "lockapp.exe"
        ) {
            continue;
        }
        if seen_exe.contains(&exe_name) {
            continue;
        }

        let Some((pid, proc_path)) = by_path
            .get(&expanded_lower)
            .or_else(|| by_exe.get(&exe_name))
            .cloned()
        else {
            continue;
        };

        let resolved_path = if !proc_path.is_empty() {
            proc_path
        } else {
            expanded.clone()
        };
        let tooltip_raw: String = sk.get_value("InitialTooltip").unwrap_or_default();
        let tooltip_line = tooltip_raw
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("");
        let app_name = normalize_tray_app_name(&exe_name, tooltip_line);
        let name_key = app_name.trim().to_lowercase();
        if name_key.is_empty() || seen_names.contains(&name_key) {
            continue;
        }
        let title = if !tooltip_line.is_empty() {
            strip_version_and_status_tail(tooltip_line)
        } else {
            app_name.clone()
        };
        let icon = get_icon_for_path(&resolved_path).or_else(|| get_icon_for_path(&expanded));

        seen_exe.insert(exe_name.clone());
        seen_names.insert(name_key);
        tray_items.push(RunningWindow {
            hwnd: 0,
            pid,
            title,
            app_name,
            exe_path: resolved_path,
            exe_name,
            is_minimized: false,
            is_foreground: false,
            is_tray_only: true,
            icon,
        });
    }

    tray_items.sort_by(|a, b| a.app_name.to_lowercase().cmp(&b.app_name.to_lowercase()));
    tray_items
}

pub fn list_running_windows() -> Vec<RunningWindow> {
    unsafe {
        record_foreground_window();
        let fg_raw = GetForegroundWindow();
        let mut fg_pid: u32 = 0;
        if !fg_raw.is_invalid() {
            GetWindowThreadProcessId(fg_raw, Some(&mut fg_pid));
        }
        let self_pid = std::process::id();
        let fg = if fg_pid == self_pid {
            last_external_foreground_hwnd()
        } else {
            fg_raw.0 as isize
        };
        let mut state = EnumState {
            self_pid,
            fg_hwnd: fg,
            items: Vec::new(),
        };
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut state as *mut _ as isize));
        let alive: HashSet<(isize, u32)> = state.items.iter().map(|w| (w.hwnd, w.pid)).collect();
        if let Ok(mut cache) = hwnd_icon_cache().lock() {
            cache.retain(|hwnd, (pid, _)| alive.contains(&(*hwnd, *pid)));
        }

        let visible_exes: HashSet<String> = state
            .items
            .iter()
            .filter(|w| !w.exe_name.is_empty())
            .map(|w| w.exe_name.clone())
            .collect();
        let mut tray_only = collect_tray_only_apps(self_pid, &visible_exes);
        state.items.append(&mut tray_only);
        state.items
    }
}

pub fn focus_or_toggle_window(hwnd_raw: isize, allow_minimize: bool) -> Result<(), String> {
    let hwnd = HWND(hwnd_raw as *mut _);
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
            LAST_EXTERNAL_FG_HWND.store(hwnd_raw, Ordering::SeqCst);
            return Ok(());
        }
        let fg = GetForegroundWindow();
        let mut fg_pid: u32 = 0;
        if !fg.is_invalid() {
            GetWindowThreadProcessId(fg, Some(&mut fg_pid));
        }
        let fg_is_self = fg_pid == std::process::id();
        let was_active = (fg == hwnd) || (fg_is_self && last_external_foreground_hwnd() == hwnd_raw);

        if allow_minimize && was_active {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
            LAST_EXTERNAL_FG_HWND.store(0, Ordering::SeqCst);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
            LAST_EXTERNAL_FG_HWND.store(hwnd_raw, Ordering::SeqCst);
        }
    }
    Ok(())
}

pub fn close_window(hwnd_raw: isize) -> Result<(), String> {
    if hwnd_raw == 0 {
        return Err("tray-only процесс не имеет окна (используйте close_process_cmd)".to_string());
    }
    let hwnd = HWND(hwnd_raw as *mut _);
    unsafe {
        PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0))
            .map_err(|e| format!("WM_CLOSE failed: {e}"))?;
    }
    Ok(())
}

struct ClosePidState {
    pid: u32,
    sent_any: bool,
    access_denied: bool,
}

unsafe extern "system" fn enum_close_pid_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let st = &mut *(lparam.0 as *mut ClosePidState);
    let mut win_pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
    if win_pid == st.pid {
        match PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) {
            Ok(()) => st.sent_any = true,
            Err(e) if e.code() == E_ACCESSDENIED => st.access_denied = true,
            Err(_) => {}
        }
    }
    BOOL(1)
}

pub fn close_process(pid: u32) -> Result<(), String> {
    if pid <= 4 || pid == std::process::id() {
        return Err("недопустимый PID процесса".to_string());
    }

    // 1. Politely send WM_CLOSE to any top-level windows (including hidden tray message windows).
    let mut close_state = ClosePidState {
        pid,
        sent_any: false,
        access_denied: false,
    };
    unsafe {
        let _ = EnumWindows(
            Some(enum_close_pid_proc),
            LPARAM(&mut close_state as *mut _ as isize),
        );
    }

    if close_state.sent_any {
        unsafe {
            if let Ok(sync_handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                let wait = WaitForSingleObject(sync_handle, 180);
                let _ = CloseHandle(sync_handle);
                if wait == WAIT_OBJECT_0 {
                    return Ok(());
                }
            }
        }
    }

    // 2. Fallback to TerminateProcess when WM_CLOSE did not exit the process.
    unsafe {
        let handle = match OpenProcess(PROCESS_TERMINATE, false, pid) {
            Ok(h) => h,
            Err(e) if e.code() == E_ACCESSDENIED || close_state.access_denied => {
                return Err("Нет прав для закрытия системного процесса".to_string());
            }
            Err(e) => return Err(format!("OpenProcess failed: {e}")),
        };
        let res = TerminateProcess(handle, 0);
        let _ = CloseHandle(handle);
        match res {
            Ok(()) => Ok(()),
            Err(e) if e.code() == E_ACCESSDENIED => {
                Err("Нет прав для закрытия системного процесса".to_string())
            }
            Err(e) => Err(format!("TerminateProcess failed: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_guid_handles_valid_and_invalid_inputs() {
        let g = parse_guid("{6D809377-6AF0-444B-8957-A3773F02200E}").expect("valid guid");
        assert_eq!(g.data1, 0x6D809377);
        assert_eq!(g.data2, 0x6AF0);
        assert_eq!(g.data3, 0x444B);
        assert!(parse_guid("not-a-guid").is_none());
        assert!(parse_guid("{кириллица}").is_none());
    }

    #[test]
    fn normalize_tray_names_cleans_versions_and_aliases() {
        assert_eq!(normalize_tray_app_name("nvcontainer.exe", "Настройки NVIDIA"), "NVIDIA");
        assert_eq!(normalize_tray_app_name("securityhealthsystray.exe", ""), "Безопасность Windows");
        assert_eq!(normalize_tray_app_name("vgtray.exe", "Vgtray"), "Vanguard");
        assert_eq!(normalize_tray_app_name("powertoys.exe", "PowerToys v0.103.3551"), "PowerToys");
        assert_eq!(normalize_tray_app_name("steam.exe", "Steam — синхронизация"), "Steam");
        assert_eq!(
            normalize_tray_app_name("poe.exe", "Poe overlay ii standalone"),
            "PoE Overlay"
        );
    }
}
