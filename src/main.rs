#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apps;
mod config;
mod icons;
mod system;
mod taskbar;
mod usage;
mod visibility;
mod win_key;
mod windows_list;

use apps::UninstallResult;
use config::{
    load_config, save_config, ActiveWidget, AppEntry, DockConfig, DockMode, Language, Palette,
    ThemeMode,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use system::{AudioSession, SystemDetail, SystemSnapshot};
use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
use winreg::RegKey;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State};
use usage::UsageSnapshot;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, HMONITOR, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowRect, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE,
};
use windows_list::RunningWindow;

fn lock_unpoison<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HitRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

struct HitState {
    rects: Vec<HitRect>,
    dpr: f64,
    has_popup_open: bool,
    is_dragging: bool,
}

#[derive(Clone)]
struct TrayMenuHandles {
    show: MenuItem<tauri::Wry>,
    mode: MenuItem<tauri::Wry>,
    win_key: MenuItem<tauri::Wry>,
    restore: MenuItem<tauri::Wry>,
    refresh: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
    tray_icon: tauri::tray::TrayIcon<tauri::Wry>,
}

struct AppState {
    config: Mutex<DockConfig>,
    save_lock: Mutex<()>,
    installed_apps: Mutex<Vec<AppEntry>>,
    usage: Mutex<UsageSnapshot>,
    hit: Arc<Mutex<HitState>>,
    force_vis_check: Arc<AtomicBool>,
    no_replace: bool,
    uninstall_watch_active: Arc<AtomicBool>,
    uninstall_watch_pending: Arc<AtomicBool>,
    tray: Mutex<Option<TrayMenuHandles>>,
}

fn update_config_and_save<F, R>(state: &AppState, mutate: F) -> Result<R, String>
where
    F: FnOnce(&mut DockConfig) -> R,
{
    let _io_guard = lock_unpoison(&state.save_lock);
    let mut next = lock_unpoison(&state.config).clone();
    let out = mutate(&mut next);
    save_config(&next)?;
    *lock_unpoison(&state.config) = next;
    Ok(out)
}

#[derive(Debug, Clone, Serialize)]
struct AppearancePayload {
    palette: Palette,
    theme: ThemeMode,
}

#[derive(Debug, Clone, Serialize)]
struct AppWithIcon {
    #[serde(flatten)]
    entry: AppEntry,
    icon: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct BootstrapPayload {
    pinned_dock: Vec<AppWithIcon>,
    pinned_start: Vec<AppWithIcon>,
    installed_apps: Vec<AppEntry>,
    running_windows: Vec<RunningWindow>,
    system: SystemSnapshot,
    usage: UsageSnapshot,
    size_mode: String,
    palette: Palette,
    theme: ThemeMode,
    dock_mode: DockMode,
    intercept_win_key: bool,
    active_widget: ActiveWidget,
    replace_taskbar: bool,
    autostart: bool,
    language: Language,
}

fn enrich_icons(entries: &[AppEntry]) -> Vec<AppWithIcon> {
    entries
        .iter()
        .map(|e| {
            let icon = if !e.target.is_empty() {
                icons::get_icon_for_path(&e.target).or_else(|| icons::get_icon_for_path(&e.path))
            } else {
                icons::get_icon_for_path(&e.path)
            };
            AppWithIcon {
                entry: e.clone(),
                icon,
            }
        })
        .collect()
}

#[tauri::command]
fn get_bootstrap(state: State<'_, AppState>) -> BootstrapPayload {
    let cfg = lock_unpoison(&state.config).clone();
    let installed = lock_unpoison(&state.installed_apps).clone();
    let usage_snap = lock_unpoison(&state.usage).clone();
    let running = windows_list::list_running_windows();
    let sys = system::get_system_snapshot();

    BootstrapPayload {
        pinned_dock: enrich_icons(&cfg.pinned_dock),
        pinned_start: enrich_icons(&cfg.pinned_start),
        installed_apps: installed,
        running_windows: running,
        system: sys,
        usage: usage_snap,
        size_mode: cfg.size_mode,
        palette: cfg.palette,
        theme: cfg.theme,
        dock_mode: cfg.dock_mode,
        intercept_win_key: cfg.intercept_win_key && !state.no_replace,
        active_widget: cfg.active_widget,
        replace_taskbar: cfg.replace_taskbar,
        autostart: cfg.autostart,
        language: cfg.language,
    }
}

#[tauri::command]
fn get_icons_batch(paths: Vec<String>) -> HashMap<String, Option<String>> {
    let mut map = HashMap::new();
    for p in paths {
        map.insert(p.clone(), icons::get_icon_for_path(&p));
    }
    map
}

#[tauri::command]
fn refresh_installed_apps(state: State<'_, AppState>) -> Vec<AppEntry> {
    let list = apps::discover_installed_apps();
    *lock_unpoison(&state.installed_apps) = list.clone();
    list
}

#[tauri::command]
fn get_running_windows() -> Vec<RunningWindow> {
    windows_list::list_running_windows()
}

#[tauri::command]
fn get_system_snapshot() -> SystemSnapshot {
    system::get_system_snapshot()
}

#[tauri::command]
fn get_system_detail() -> SystemDetail {
    system::get_system_detail()
}

#[tauri::command]
fn get_usage_snapshot(state: State<'_, AppState>) -> UsageSnapshot {
    lock_unpoison(&state.usage).clone()
}

#[tauri::command]
fn refresh_usage_now(app: AppHandle, state: State<'_, AppState>) -> UsageSnapshot {
    let prev = lock_unpoison(&state.usage).clone();
    let fresh = usage::fetch_all_usage(Some(&prev));
    *lock_unpoison(&state.usage) = fresh.clone();
    let _ = app.emit("usage://updated", &fresh);
    fresh
}

#[tauri::command]
fn set_hit_rects(
    rects: Vec<HitRect>,
    dpr: f64,
    has_popup_open: bool,
    is_dragging: Option<bool>,
    state: State<'_, AppState>,
) {
    let mut h = lock_unpoison(&state.hit);
    h.rects = rects;
    h.dpr = if dpr > 0.25 { dpr } else { 1.0 };
    h.has_popup_open = has_popup_open;
    h.is_dragging = is_dragging.unwrap_or(false);
}

#[tauri::command]
fn launch_app_cmd(path: String, as_admin: bool) -> Result<(), String> {
    apps::launch_app(&path, as_admin)
}

#[tauri::command]
fn launch_uri_cmd(uri: String) -> Result<(), String> {
    apps::launch_uri(&uri)
}

#[tauri::command]
fn reveal_app_cmd(path: String, target: String) -> Result<(), String> {
    apps::reveal_in_explorer(&path, &target)
}

#[tauri::command]
fn create_desktop_shortcut(
    name: String,
    path: String,
    target: String,
    is_uwp: bool,
    drop_x: Option<i32>,
    drop_y: Option<i32>,
) -> Result<String, String> {
    apps::create_desktop_shortcut(&name, &path, &target, is_uwp, drop_x, drop_y)
}

fn rescan_and_prune_apps(app: &AppHandle) -> bool {
    let list = apps::discover_installed_apps();
    let state = app.state::<AppState>();

    let changed_installed = {
        let mut cur = lock_unpoison(&state.installed_apps);
        let diff = cur.len() != list.len()
            || cur
                .iter()
                .zip(list.iter())
                .any(|(a, b)| a.path != b.path || a.name != b.name);
        if diff {
            *cur = list.clone();
        }
        diff
    };

    if changed_installed && !list.is_empty() {
        let _ = app.emit("apps://updated", &list);

        // Guard against transient Get-StartApps failures wiping shell: UWP pins.
        let has_uwp_results = list.iter().any(|a| a.is_uwp);
        let alive_paths: std::collections::HashSet<String> =
            list.iter().map(|a| a.path.to_lowercase()).collect();

        let (start_to_emit, dock_to_emit) = {
            let _io_guard = lock_unpoison(&state.save_lock);
            let mut next = lock_unpoison(&state.config).clone();

            let before_start = next.pinned_start.len();
            next.pinned_start.retain(|e| {
                let p = e.path.to_lowercase();
                if p.starts_with("shell:") {
                    !has_uwp_results || alive_paths.contains(&p)
                } else {
                    std::path::Path::new(&e.path).exists()
                }
            });
            let start_changed = next.pinned_start.len() != before_start;

            let before_dock = next.pinned_dock.len();
            next.pinned_dock.retain(|e| {
                let p = e.path.to_lowercase();
                if p.starts_with("shell:") {
                    !has_uwp_results || alive_paths.contains(&p)
                } else {
                    std::path::Path::new(&e.path).exists()
                }
            });
            let dock_changed = next.pinned_dock.len() != before_dock;

            if start_changed || dock_changed {
                let _ = save_config(&next);
                let s = start_changed.then(|| next.pinned_start.clone());
                let d = dock_changed.then(|| next.pinned_dock.clone());
                *lock_unpoison(&state.config) = next;
                (s, d)
            } else {
                (None, None)
            }
        };

        if let Some(pins) = start_to_emit {
            let _ = app.emit("pins://start-updated", enrich_icons(&pins));
        }
        if let Some(pins) = dock_to_emit {
            let _ = app.emit("pins://dock-updated", enrich_icons(&pins));
        }
    }

    changed_installed
}

struct WatchFlagGuard(Arc<AtomicBool>);

impl Drop for WatchFlagGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[tauri::command]
fn uninstall_app_cmd(
    name: String,
    path: String,
    target: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> UninstallResult {
    let res = apps::uninstall_app(&name, &path, &target);
    if res.ok {
        let active = state.uninstall_watch_active.clone();
        let pending = state.uninstall_watch_pending.clone();
        if active
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            pending.store(true, Ordering::Release);
            return res;
        }
        let handle = app.clone();
        std::thread::spawn(move || {
            let _guard = WatchFlagGuard(active);
            loop {
                pending.store(false, Ordering::Release);
                for _ in 0..24 {
                    std::thread::sleep(Duration::from_millis(2500));
                    if rescan_and_prune_apps(&handle) {
                        std::thread::sleep(Duration::from_millis(2500));
                        let _ = rescan_and_prune_apps(&handle);
                        break;
                    }
                }
                if !pending.swap(false, Ordering::AcqRel) {
                    break;
                }
            }
        });
    }
    res
}

#[tauri::command]
fn focus_window_cmd(hwnd: isize, allow_minimize: bool) -> Result<(), String> {
    windows_list::focus_or_toggle_window(hwnd, allow_minimize)
}

#[tauri::command]
fn close_window_cmd(hwnd: isize) -> Result<(), String> {
    windows_list::close_window(hwnd)
}

#[tauri::command]
fn close_process_cmd(pid: u32) -> Result<(), String> {
    windows_list::close_process(pid)
}

#[tauri::command]
fn switch_keyboard_lang_cmd() -> Result<(), String> {
    system::switch_keyboard_layout()
}

#[tauri::command]
fn set_volume_cmd(percent: u32) -> Result<(), String> {
    system::set_volume(percent)
}

#[tauri::command]
fn toggle_mute_cmd() -> Result<bool, String> {
    system::toggle_mute()
}

#[tauri::command]
fn get_audio_sessions() -> Vec<AudioSession> {
    system::get_audio_sessions()
}

#[tauri::command]
fn set_session_volume(session_id: String, percent: u32) -> Result<(), String> {
    system::set_session_volume(&session_id, percent)
}

#[tauri::command]
fn toggle_session_mute(session_id: String) -> Result<bool, String> {
    system::toggle_session_mute(&session_id)
}

#[tauri::command]
fn power_action_cmd(action: String) -> Result<(), String> {
    system::power_action(&action)
}

#[tauri::command]
fn toggle_pin_dock(entry: AppEntry, state: State<'_, AppState>) -> Result<Vec<AppWithIcon>, String> {
    let pinned = update_config_and_save(&state, |cfg| {
        let key = entry.path.to_lowercase();
        if let Some(pos) = cfg
            .pinned_dock
            .iter()
            .position(|e| e.path.to_lowercase() == key)
        {
            cfg.pinned_dock.remove(pos);
        } else {
            cfg.pinned_dock.push(entry);
        }
        cfg.pinned_dock.clone()
    })?;
    Ok(enrich_icons(&pinned))
}

#[tauri::command]
fn toggle_pin_start(entry: AppEntry, state: State<'_, AppState>) -> Result<Vec<AppWithIcon>, String> {
    let pinned = update_config_and_save(&state, |cfg| {
        let key = entry.path.to_lowercase();
        if let Some(pos) = cfg
            .pinned_start
            .iter()
            .position(|e| e.path.to_lowercase() == key)
        {
            cfg.pinned_start.remove(pos);
        } else {
            cfg.pinned_start.push(entry);
        }
        cfg.pinned_start.clone()
    })?;
    Ok(enrich_icons(&pinned))
}

#[tauri::command]
fn set_size_mode(mode: String, state: State<'_, AppState>) -> Result<String, String> {
    let normalized = if mode == "glass" {
        "glass".to_string()
    } else {
        "compact".to_string()
    };
    update_config_and_save(&state, |cfg| {
        cfg.size_mode = normalized.clone();
    })?;
    state.force_vis_check.store(true, Ordering::Release);
    Ok(normalized)
}

#[tauri::command]
fn set_dock_mode(
    mode: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DockMode, String> {
    let parsed = DockMode::parse(&mode)
        .ok_or_else(|| format!("неизвестный режим дока: {mode}"))?;
    update_config_and_save(&state, |cfg| {
        cfg.dock_mode = parsed;
    })?;
    state.force_vis_check.store(true, Ordering::Release);
    apply_tray_locale(&app);
    let _ = app.emit("dock://mode-updated", parsed);
    Ok(parsed)
}

#[tauri::command]
fn set_palette(
    palette: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Palette, String> {
    let parsed = Palette::parse(&palette)
        .ok_or_else(|| format!("неизвестная палитра: {palette}"))?;
    let theme = update_config_and_save(&state, |cfg| {
        cfg.palette = parsed;
        cfg.theme
    })?;
    let _ = app.emit(
        "appearance://updated",
        AppearancePayload {
            palette: parsed,
            theme,
        },
    );
    Ok(parsed)
}

#[tauri::command]
fn set_theme(
    theme: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ThemeMode, String> {
    let parsed = ThemeMode::parse(&theme)
        .ok_or_else(|| format!("неизвестная тема: {theme}"))?;
    let palette = update_config_and_save(&state, |cfg| {
        cfg.theme = parsed;
        cfg.palette
    })?;
    let _ = app.emit(
        "appearance://updated",
        AppearancePayload {
            palette,
            theme: parsed,
        },
    );
    Ok(parsed)
}

#[tauri::command]
fn set_intercept_win_key(
    enabled: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    update_config_and_save(&state, |cfg| {
        cfg.intercept_win_key = enabled;
    })?;
    let effective = enabled && !state.no_replace;
    win_key::set_enabled(effective);
    apply_tray_locale(&app);
    let _ = app.emit("dock://win-key-updated", effective);
    Ok(effective)
}

#[tauri::command]
fn set_language(
    language: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DockConfig, String> {
    let parsed = Language::parse(&language)
        .ok_or_else(|| format!("неизвестный язык: {language}"))?;
    let updated = update_config_and_save(&state, |cfg| {
        cfg.language = parsed;
        cfg.clone()
    })?;
    apply_tray_locale(&app);
    let _ = app.emit("dock://language-updated", parsed);
    Ok(updated)
}

#[tauri::command]
fn set_active_widget(widget: String, state: State<'_, AppState>) -> Result<DockConfig, String> {
    let parsed = ActiveWidget::parse(&widget)
        .ok_or_else(|| format!("неизвестный виджет: {widget}"))?;
    update_config_and_save(&state, |cfg| {
        cfg.active_widget = parsed;
        cfg.clone()
    })
}

#[tauri::command]
fn set_replace_taskbar(
    enabled: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DockConfig, String> {
    let updated = update_config_and_save(&state, |cfg| {
        cfg.replace_taskbar = enabled;
        cfg.clone()
    })?;
    if !state.no_replace {
        if enabled {
            taskbar::hide_windows_taskbar();
        } else {
            taskbar::restore_windows_taskbar();
        }
        position_dock_window(&app);
        state.force_vis_check.store(true, Ordering::Release);
    }
    Ok(updated)
}

const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "dockdock";

fn apply_autostart_registry(enabled: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Не удалось определить путь к dockdock.exe: {e}"))?;
        let quoted = format!("\"{}\"", exe.to_string_lossy());
        let (key, _) = hkcu
            .create_subkey(RUN_KEY_PATH)
            .map_err(|e| format!("Не удалось открыть раздел автозапуска в реестре: {e}"))?;
        key.set_value(RUN_VALUE_NAME, &quoted)
            .map_err(|e| format!("Не удалось записать автозапуск в реестр: {e}"))?;
    } else {
        match hkcu.open_subkey_with_flags(RUN_KEY_PATH, KEY_SET_VALUE) {
            Ok(key) => match key.delete_value(RUN_VALUE_NAME) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(format!("Не удалось удалить автозапуск из реестра: {e}"));
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!("Не удалось открыть раздел автозапуска в реестре: {e}"));
            }
        }
    }
    Ok(())
}

#[tauri::command]
fn set_autostart(enabled: bool, state: State<'_, AppState>) -> Result<DockConfig, String> {
    apply_autostart_registry(enabled)?;
    update_config_and_save(&state, |cfg| {
        cfg.autostart = enabled;
        cfg.clone()
    })
}

#[tauri::command]
fn open_config_dir() -> Result<(), String> {
    let path = config::config_path();
    let dir = path
        .parent()
        .ok_or_else(|| "Не удалось определить папку конфигурации".to_string())?;
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Не удалось создать папку конфигурации: {e}"))?;
    std::process::Command::new("explorer.exe")
        .arg(dir)
        .spawn()
        .map_err(|e| format!("Не удалось открыть Проводник: {e}"))?;
    Ok(())
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    win_key::uninstall_hook();
    taskbar::restore_windows_taskbar();
    app.exit(0);
}

#[tauri::command]
fn restore_taskbar_cmd() {
    taskbar::restore_windows_taskbar();
}

fn compute_overlay_rect(bounds: RECT) -> Option<(i32, i32, i32, i32)> {
    let area_w = bounds.right.saturating_sub(bounds.left);
    let area_h = bounds.bottom.saturating_sub(bounds.top);
    if area_w < 320 || area_h < 240 {
        return None;
    }
    // Keep full monitor width and 1px shy of full height so DWM does not treat the
    // transparent overlay as an exclusive fullscreen window, while staying flush to bottom.
    let h = area_h - 1;
    let x = bounds.left;
    let y = bounds.bottom - h;
    Some((x, y, area_w, h))
}

fn primary_monitor_info() -> Option<(HMONITOR, MONITORINFO)> {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        if hmon.is_invalid() {
            return None;
        }
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(hmon, &mut mi).as_bool().then_some((hmon, mi))
    }
}

fn position_dock_window(app: &AppHandle) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let Ok(hwnd_raw) = win.hwnd() else {
        return;
    };
    let Some((_, mi)) = primary_monitor_info() else {
        return;
    };
    let bounds = if taskbar::is_taskbar_hidden() {
        mi.rcMonitor
    } else {
        mi.rcWork
    };
    let Some((x, y, w, h)) = compute_overlay_rect(bounds) else {
        return;
    };
    // Atomic SetWindowPos keeps overlay flush to primary monitor bottom without stealing focus.
    unsafe {
        let _ = SetWindowPos(
            HWND(hwnd_raw.0 as *mut _),
            Some(HWND_TOPMOST),
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE,
        );
    }
}

fn seed_default_start_pins(cfg: &mut DockConfig, installed: &[AppEntry]) {
    if !cfg.pinned_start.is_empty() || installed.is_empty() {
        return;
    }
    let preferred = [
        "claude",
        "curseforge",
        "discord",
        "excel",
        "nvidia",
        "powerpoint",
        "powershell",
        "riot",
        "steam",
        "telegram",
        "antigravity",
        "arke",
        "zen",
        "bitwarden",
        "everything",
        "chatgpt",
        "gemini",
        "bb",
    ];
    let mut picked = Vec::new();
    for want in preferred {
        if picked.len() >= 9 {
            break;
        }
        if let Some(found) = installed
            .iter()
            .find(|a| a.name.to_lowercase().contains(want) && !picked.iter().any(|p: &AppEntry| p.path == a.path))
        {
            picked.push(found.clone());
        }
    }
    if picked.len() < 9 {
        for app in installed {
            if picked.len() >= 9 {
                break;
            }
            if !picked.iter().any(|p| p.path == app.path) {
                picked.push(app.clone());
            }
        }
    }
    if !picked.is_empty() {
        cfg.pinned_start = picked;
    }
}

fn start_hit_test_loop(
    app: AppHandle,
    hit: Arc<Mutex<HitState>>,
    force_vis_check: Arc<AtomicBool>,
    force_reveal_once: Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        let mut ignoring = true;
        let mut prev_mouse_down = false;
        let mut tracker = visibility::VisibilityTracker::new();
        let mut env = visibility::EnvState::default();
        let mut last_probe = Instant::now()
            .checked_sub(Duration::from_secs(1))
            .unwrap_or_else(Instant::now);
        let mut tracked_bounds: Option<(i32, i32, i32, i32)> = None;
        let mut mismatch_since: Option<Instant> = None;
        let mut mismatch_count: u32 = 0;
        let mut align_attempts: u32 = 0;
        let mut align_cooldown_until: Option<Instant> = None;

        loop {
            std::thread::sleep(Duration::from_millis(24));
            windows_list::record_foreground_window();
            let Some(win) = app.get_webview_window("main") else {
                continue;
            };
            let Ok(hwnd_raw) = win.hwnd() else {
                continue;
            };
            let hwnd = HWND(hwnd_raw.0 as *mut _);
            let mut wr = RECT::default();
            let mut pt = POINT::default();
            let rect_ok =
                unsafe { GetWindowRect(hwnd, &mut wr).is_ok() && GetCursorPos(&mut pt).is_ok() };
            let Some((hmon, mi)) = primary_monitor_info() else {
                continue;
            };
            if !rect_ok {
                continue;
            }
            let mon_rect = mi.rcMonitor;
            let target_bounds = if taskbar::is_taskbar_hidden() {
                mi.rcMonitor
            } else {
                mi.rcWork
            };

            let ldown = unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 };
            let rdown = unsafe { (GetAsyncKeyState(VK_RBUTTON.0 as i32) as u16 & 0x8000) != 0 };
            let down = ldown || rdown;
            let just_clicked = down && !prev_mouse_down;
            prev_mouse_down = down;

            let (inside, has_popup, is_dragging, dpr) = {
                let st = lock_unpoison(&hit);
                let dpr = st.dpr;
                let lx = (pt.x - wr.left) as f64 / dpr;
                let ly = (pt.y - wr.top) as f64 / dpr;
                let hit_any = st
                    .rects
                    .iter()
                    .any(|r| lx >= r.x && lx <= r.x + r.w && ly >= r.y && ly <= r.y + r.h);
                (hit_any, st.has_popup_open, st.is_dragging, dpr)
            };

            let (dock_mode, is_glass, replace_taskbar, no_replace) = {
                let state = app.state::<AppState>();
                let cfg = lock_unpoison(&state.config);
                (
                    cfg.dock_mode,
                    cfg.size_mode == "glass",
                    cfg.replace_taskbar,
                    state.no_replace,
                )
            };

            let now = Instant::now();
            let reveal_req = force_reveal_once.swap(false, Ordering::AcqRel);
            let forced = force_vis_check.swap(false, Ordering::AcqRel);
            if reveal_req || forced || now.saturating_duration_since(last_probe) >= Duration::from_millis(120) {
                let strip_h_logical = if is_glass { 92.0 } else { 76.0 };
                let strip_h_px = (strip_h_logical * dpr).round().max(48.0) as i32;
                env = visibility::probe_environment(dock_mode, hmon, mon_rect, strip_h_px);
                last_probe = now;

                if let Some(exp @ (ex, ey, ew, eh)) = compute_overlay_rect(target_bounds) {
                    let bounds_mismatch = wr.left != ex
                        || wr.top != ey
                        || wr.right != ex + ew
                        || wr.bottom != ey + eh;

                    if tracked_bounds != Some(exp) {
                        // Target monitor geometry changed (e.g. DPMS wake / resolution / DPI).
                        // Reset debounce so we wait for topology to settle before repositioning.
                        tracked_bounds = Some(exp);
                        mismatch_since = bounds_mismatch.then_some(now);
                        mismatch_count = u32::from(bounds_mismatch);
                        align_attempts = 0;
                        align_cooldown_until = None;
                    } else if !bounds_mismatch {
                        mismatch_since = None;
                        mismatch_count = 0;
                        align_attempts = 0;
                        align_cooldown_until = None;
                    } else if align_cooldown_until.is_none_or(|until| now >= until) {
                        mismatch_count = mismatch_count.saturating_add(1);
                        let since = *mismatch_since.get_or_insert(now);
                        if mismatch_count >= 2
                            && now.saturating_duration_since(since) >= Duration::from_millis(360)
                        {
                            if !no_replace && replace_taskbar && taskbar::is_taskbar_hidden() {
                                taskbar::ensure_hidden_if_visible();
                            }
                            position_dock_window(&app);
                            let _ = app.emit("dock://window-bounds-changed", ());
                            mismatch_since = None;
                            mismatch_count = 0;
                            align_attempts = align_attempts.saturating_add(1);
                            if align_attempts >= 3 {
                                align_cooldown_until = Some(now + Duration::from_secs(2));
                                align_attempts = 0;
                            }
                        }
                    }
                } else {
                    // Ignore transient degenerate monitor rectangles (e.g. 0x0 during DPMS sleep).
                    tracked_bounds = None;
                    mismatch_since = None;
                    mismatch_count = 0;
                }
            }

            let hot_edge = visibility::is_cursor_on_hot_edge(pt, &mon_rect);
            let hold_popup = has_popup || is_dragging || reveal_req;
            let inside_for_hold = if tracker.is_hidden() {
                false
            } else {
                inside || is_dragging
            };
            if let Some(ev) =
                tracker.tick(now, dock_mode, env, hot_edge, inside_for_hold, hold_popup)
            {
                let _ = app.emit("dock://visibility", ev);
            }

            let hidden = tracker.is_hidden();
            let should_ignore = hidden || (!inside && !is_dragging && !reveal_req);
            if should_ignore != ignoring {
                let _ = win.set_ignore_cursor_events(should_ignore);
                ignoring = should_ignore;
            }

            if !hidden && !is_dragging && just_clicked && !inside && has_popup {
                let _ = app.emit("dock://dismiss-popups", ());
            }
        }
    });
}

fn start_background_pollers(app: AppHandle) {
    // 0. Seed per-process CPU baseline quietly so the first System panel open shows live CPU%
    std::thread::spawn(|| {
        system::seed_proc_cpu_baseline();
    });

    // 1. Installed apps initial scan + emit update
    let app_scan = app.clone();
    std::thread::spawn(move || {
        let installed = apps::discover_installed_apps();
        let state = app_scan.state::<AppState>();
        let updated_start = {
            let _io_guard = lock_unpoison(&state.save_lock);
            let mut next = lock_unpoison(&state.config).clone();
            if next.pinned_start.is_empty() && !installed.is_empty() {
                seed_default_start_pins(&mut next, &installed);
                if !next.pinned_start.is_empty() {
                    let _ = save_config(&next);
                    let pins = next.pinned_start.clone();
                    *lock_unpoison(&state.config) = next;
                    Some(pins)
                } else {
                    None
                }
            } else {
                None
            }
        };
        *lock_unpoison(&state.installed_apps) = installed.clone();
        let _ = app_scan.emit("apps://updated", &installed);
        if let Some(pins) = updated_start {
            let _ = app_scan.emit("pins://start-updated", enrich_icons(&pins));
        }
    });

    // 2. AI Usage poller (immediate + every 90s)
    let app_usage = app.clone();
    std::thread::spawn(move || {
        loop {
            let state = app_usage.state::<AppState>();
            let prev = lock_unpoison(&state.usage).clone();
            let fresh = usage::fetch_all_usage(Some(&prev));
            *lock_unpoison(&state.usage) = fresh.clone();
            let _ = app_usage.emit("usage://updated", &fresh);
            std::thread::sleep(Duration::from_secs(90));
        }
    });
}

fn tray_mode_label(lang: Language, mode: DockMode) -> &'static str {
    match (lang, mode) {
        (Language::Ru, DockMode::Smart) => "Режим: Умный показ",
        (Language::Ru, DockMode::Always) => "Режим: Всегда",
        (Language::Ru, DockMode::Fullscreen) => "Режим: Полный экран",
        (Language::Ru, DockMode::AutoHide) => "Режим: Автоскрытие",
        (Language::En, DockMode::Smart) => "Mode: Smart",
        (Language::En, DockMode::Always) => "Mode: Always",
        (Language::En, DockMode::Fullscreen) => "Mode: Fullscreen",
        (Language::En, DockMode::AutoHide) => "Mode: Auto-hide",
    }
}

fn tray_win_key_label(lang: Language, enabled: bool) -> &'static str {
    match (lang, enabled) {
        (Language::Ru, true) => "Перехват Win: Вкл",
        (Language::Ru, false) => "Перехват Win: Выкл",
        (Language::En, true) => "Win key hook: On",
        (Language::En, false) => "Win key hook: Off",
    }
}

fn tray_tooltip(lang: Language) -> &'static str {
    match lang {
        Language::Ru => "dockdock v0.8.1 · Ctrl+Alt+Shift+Q — выход и возврат панели Windows",
        Language::En => "dockdock v0.8.1 · Ctrl+Alt+Shift+Q — exit & restore taskbar",
    }
}

fn tray_static_labels(lang: Language) -> (&'static str, &'static str, &'static str, &'static str) {
    match lang {
        Language::Ru => (
            "Показать dockdock",
            "Вернуть панель Windows",
            "Обновить AI Usage",
            "Выход и вернуть панель (Ctrl+Alt+Shift+Q)",
        ),
        Language::En => (
            "Show dockdock",
            "Restore Windows taskbar",
            "Refresh AI Usage",
            "Exit & restore taskbar (Ctrl+Alt+Shift+Q)",
        ),
    }
}

fn apply_tray_locale(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (lang, mode, win_enabled) = {
        let cfg = lock_unpoison(&state.config);
        (cfg.language, cfg.dock_mode, cfg.intercept_win_key && !state.no_replace)
    };
    let handles = lock_unpoison(&state.tray).clone();
    let Some(h) = handles else {
        return;
    };
    let (show_t, restore_t, refresh_t, quit_t) = tray_static_labels(lang);
    let _ = h.show.set_text(show_t);
    let _ = h.mode.set_text(tray_mode_label(lang, mode));
    let _ = h.win_key.set_text(tray_win_key_label(lang, win_enabled));
    let _ = h.restore.set_text(restore_t);
    let _ = h.refresh.set_text(refresh_t);
    let _ = h.quit.set_text(quit_t);
    let _ = h.tray_icon.set_tooltip(Some(tray_tooltip(lang)));
}

fn setup_tray_icon(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let (lang, mode, win_enabled) = {
        let cfg = lock_unpoison(&state.config);
        (cfg.language, cfg.dock_mode, cfg.intercept_win_key && !state.no_replace)
    };
    let (show_t, restore_t, refresh_t, quit_t) = tray_static_labels(lang);
    let show_i = MenuItem::with_id(app, "show", show_t, true, None::<&str>)?;
    let mode_i = MenuItem::with_id(
        app,
        "toggle_mode",
        tray_mode_label(lang, mode),
        true,
        None::<&str>,
    )?;
    let win_key_i = MenuItem::with_id(
        app,
        "toggle_win_key",
        tray_win_key_label(lang, win_enabled),
        true,
        None::<&str>,
    )?;
    let restore_i = MenuItem::with_id(app, "restore", restore_t, true, None::<&str>)?;
    let refresh_i = MenuItem::with_id(app, "refresh", refresh_t, true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", quit_t, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_i, &mode_i, &win_key_i, &restore_i, &refresh_i, &quit_i])?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip(tray_tooltip(lang))
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                position_dock_window(app);
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.show();
                }
            }
            "toggle_mode" => {
                let state = app.state::<AppState>();
                if let Ok(next_mode) = update_config_and_save(&state, |cfg| {
                    let next = if cfg.dock_mode == DockMode::Always {
                        DockMode::Smart
                    } else {
                        DockMode::Always
                    };
                    cfg.dock_mode = next;
                    next
                }) {
                    state.force_vis_check.store(true, Ordering::Release);
                    apply_tray_locale(app);
                    let _ = app.emit("dock://mode-updated", next_mode);
                }
            }
            "toggle_win_key" => {
                let state = app.state::<AppState>();
                if let Ok(next_enabled) = update_config_and_save(&state, |cfg| {
                    let next = !cfg.intercept_win_key;
                    cfg.intercept_win_key = next;
                    next
                }) {
                    let effective = next_enabled && !state.no_replace;
                    win_key::set_enabled(effective);
                    apply_tray_locale(app);
                    let _ = app.emit("dock://win-key-updated", effective);
                }
            }
            "restore" => {
                taskbar::restore_windows_taskbar();
                position_dock_window(app);
            }
            "refresh" => {
                let handle = app.clone();
                std::thread::spawn(move || {
                    let state = handle.state::<AppState>();
                    let prev = lock_unpoison(&state.usage).clone();
                    let fresh = usage::fetch_all_usage(Some(&prev));
                    *lock_unpoison(&state.usage) = fresh.clone();
                    let _ = handle.emit("usage://updated", &fresh);
                });
            }
            "quit" => {
                win_key::uninstall_hook();
                taskbar::restore_windows_taskbar();
                app.exit(0);
            }
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    let tray_icon = builder.build(app)?;
    *lock_unpoison(&state.tray) = Some(TrayMenuHandles {
        show: show_i,
        mode: mode_i,
        win_key: win_key_i,
        restore: restore_i,
        refresh: refresh_i,
        quit: quit_i,
        tray_icon,
    });
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--restore-taskbar") {
        taskbar::restore_windows_taskbar();
        return;
    }
    let no_replace = args.iter().any(|a| a == "--no-replace");

    // Always remove Win-key hook and restore Windows taskbar on panic
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        win_key::uninstall_hook();
        taskbar::restore_windows_taskbar();
        prev_hook(info);
    }));

    let cfg = load_config();
    let initial_win_intercept = !no_replace && cfg.intercept_win_key;
    let initial_replace_taskbar = !no_replace && cfg.replace_taskbar;
    let hit = Arc::new(Mutex::new(HitState {
        rects: Vec::new(),
        dpr: 1.0,
        has_popup_open: false,
        is_dragging: false,
    }));

    let force_vis_check = Arc::new(AtomicBool::new(true));
    let force_reveal_once = Arc::new(AtomicBool::new(false));

    let state = AppState {
        config: Mutex::new(cfg),
        save_lock: Mutex::new(()),
        installed_apps: Mutex::new(Vec::new()),
        usage: Mutex::new(UsageSnapshot::default()),
        hit: hit.clone(),
        force_vis_check: force_vis_check.clone(),
        no_replace,
        uninstall_watch_active: Arc::new(AtomicBool::new(false)),
        uninstall_watch_pending: Arc::new(AtomicBool::new(false)),
        tray: Mutex::new(None),
    };

    let app = tauri::Builder::default()
        .manage(state)
        .setup(move |app| {
            taskbar::spawn_emergency_hotkey_thread();
            if initial_replace_taskbar {
                taskbar::hide_windows_taskbar();
            }
            let handle_for_win = app.handle().clone();
            let reveal_for_win = force_reveal_once.clone();
            win_key::spawn_hook_thread(initial_win_intercept, move || {
                reveal_for_win.store(true, Ordering::Release);
                if let Some(win) = handle_for_win.get_webview_window("main") {
                    let _ = win.set_ignore_cursor_events(false);
                    let _ = win.set_focus();
                }
                let _ = handle_for_win.emit("dock://toggle-start", ());
            });
            position_dock_window(app.handle());
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_ignore_cursor_events(true);
            }
            let _ = setup_tray_icon(app.handle());
            start_hit_test_loop(
                app.handle().clone(),
                hit.clone(),
                force_vis_check.clone(),
                force_reveal_once.clone(),
            );
            start_background_pollers(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap,
            get_icons_batch,
            refresh_installed_apps,
            get_running_windows,
            get_system_snapshot,
            get_system_detail,
            get_usage_snapshot,
            refresh_usage_now,
            set_hit_rects,
            launch_app_cmd,
            launch_uri_cmd,
            reveal_app_cmd,
            create_desktop_shortcut,
            uninstall_app_cmd,
            focus_window_cmd,
            close_window_cmd,
            close_process_cmd,
            switch_keyboard_lang_cmd,
            set_volume_cmd,
            toggle_mute_cmd,
            get_audio_sessions,
            set_session_volume,
            toggle_session_mute,
            power_action_cmd,
            toggle_pin_dock,
            toggle_pin_start,
            set_size_mode,
            set_dock_mode,
            set_palette,
            set_theme,
            set_intercept_win_key,
            set_language,
            set_active_widget,
            set_replace_taskbar,
            set_autostart,
            open_config_dir,
            restore_taskbar_cmd,
            quit_app,
        ])
        .build(tauri::generate_context!())
        .expect("error while building dockdock");

    app.run(|_app_handle, event| {
        if matches!(event, tauri::RunEvent::Exit | tauri::RunEvent::ExitRequested { .. }) {
            win_key::uninstall_hook();
            taskbar::restore_windows_taskbar();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compute_overlay_rect_handles_monitor_and_workarea() {
        let mon_1440p = RECT {
            left: 0,
            top: 0,
            right: 2560,
            bottom: 1440,
        };
        assert_eq!(compute_overlay_rect(mon_1440p), Some((0, 1, 2560, 1439)));

        let work_with_taskbar = RECT {
            left: 0,
            top: 0,
            right: 2560,
            bottom: 1392,
        };
        assert_eq!(
            compute_overlay_rect(work_with_taskbar),
            Some((0, 1, 2560, 1391))
        );
    }

    #[test]
    fn compute_overlay_rect_rejects_degenerate_bounds() {
        assert_eq!(compute_overlay_rect(RECT::default()), None);
        assert_eq!(
            compute_overlay_rect(RECT {
                left: 0,
                top: 0,
                right: 100,
                bottom: 100,
            }),
            None
        );
        assert_eq!(
            compute_overlay_rect(RECT {
                left: 500,
                top: 200,
                right: 300,
                bottom: 100,
            }),
            None
        );
    }
}
