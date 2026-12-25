use crate::config::DockMode;
use serde::Serialize;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::Graphics::Gdi::{
    MonitorFromWindow, HMONITOR, MONITOR_DEFAULTTONULL,
};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed, GWL_EXSTYLE, GWL_STYLE,
    WS_CAPTION, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};
use windows_core::BOOL;

pub const DWELL_DEFAULT: Duration = Duration::from_millis(110);
pub const DWELL_D3D_GAME: Duration = Duration::from_millis(350);
pub const HIDE_GRACE: Duration = Duration::from_millis(450);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HideReason {
    Visible,
    Fullscreen,
    Overlap,
    Autohide,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct VisibilityEvent {
    pub hidden: bool,
    pub reason: HideReason,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EnvState {
    pub is_d3d_fullscreen: bool,
    pub is_fullscreen: bool,
    pub is_overlapping: bool,
}

/// Pure state machine managing dock visibility, hot-edge dwell, and leave grace period.
#[derive(Debug)]
pub struct VisibilityTracker {
    hidden: bool,
    reason: HideReason,
    edge_hover_since: Option<Instant>,
    leave_since: Option<Instant>,
}

impl Default for VisibilityTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl VisibilityTracker {
    pub fn new() -> Self {
        Self {
            hidden: false,
            reason: HideReason::Visible,
            edge_hover_since: None,
            leave_since: None,
        }
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    pub fn current_event(&self) -> VisibilityEvent {
        VisibilityEvent {
            hidden: self.hidden,
            reason: self.reason,
        }
    }

    /// Advances the visibility state machine.
    /// Returns `Some(event)` only when `(hidden, reason)` changes.
    pub fn tick(
        &mut self,
        now: Instant,
        mode: DockMode,
        env: EnvState,
        cursor_on_hot_edge: bool,
        cursor_inside_dock: bool,
        has_popup_open: bool,
    ) -> Option<VisibilityEvent> {
        let prev = self.current_event();
        let suppress = target_hide_reason(mode, env);

        match suppress {
            None => {
                self.hidden = false;
                self.reason = HideReason::Visible;
                self.edge_hover_since = None;
                self.leave_since = None;
            }
            Some(hide_reason) => {
                if self.hidden {
                    self.leave_since = None;
                    if has_popup_open {
                        self.hidden = false;
                        self.reason = HideReason::Visible;
                        self.edge_hover_since = None;
                    } else if cursor_on_hot_edge {
                        let dwell = if env.is_d3d_fullscreen {
                            DWELL_D3D_GAME
                        } else {
                            DWELL_DEFAULT
                        };
                        let start = *self.edge_hover_since.get_or_insert(now);
                        if now.saturating_duration_since(start) >= dwell {
                            self.hidden = false;
                            self.reason = HideReason::Visible;
                            self.edge_hover_since = None;
                        } else {
                            self.reason = hide_reason;
                        }
                    } else {
                        self.edge_hover_since = None;
                        self.reason = hide_reason;
                    }
                } else {
                    self.edge_hover_since = None;
                    if cursor_on_hot_edge || cursor_inside_dock || has_popup_open {
                        self.leave_since = None;
                    } else {
                        let start = *self.leave_since.get_or_insert(now);
                        if now.saturating_duration_since(start) >= HIDE_GRACE {
                            self.hidden = true;
                            self.reason = hide_reason;
                            self.leave_since = None;
                        }
                    }
                }
            }
        }

        let next = self.current_event();
        (next != prev).then_some(next)
    }
}

fn target_hide_reason(mode: DockMode, env: EnvState) -> Option<HideReason> {
    match mode {
        DockMode::Always => None,
        DockMode::AutoHide => Some(HideReason::Autohide),
        DockMode::Fullscreen => env.is_fullscreen.then_some(HideReason::Fullscreen),
        DockMode::Smart => {
            if env.is_fullscreen {
                Some(HideReason::Fullscreen)
            } else if env.is_overlapping {
                Some(HideReason::Overlap)
            } else {
                None
            }
        }
    }
}

pub fn is_cursor_on_hot_edge(pt: POINT, mon: &RECT) -> bool {
    pt.x >= mon.left && pt.x < mon.right && pt.y >= mon.bottom - 4 && pt.y <= mon.bottom
}

fn is_shell_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "DV2ControlHost"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "Windows.UI.Core.CoreWindow"
    )
}

fn get_class_name(hwnd: HWND) -> String {
    unsafe {
        let mut buf = [0u16; 128];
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

fn get_window_frame_rect(hwnd: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    let ok = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut _ as *mut _,
            std::mem::size_of::<RECT>() as u32,
        )
        .is_ok()
            || GetWindowRect(hwnd, &mut r).is_ok()
    };
    if ok && (r.right - r.left) >= 8 && (r.bottom - r.top) >= 8 {
        Some(r)
    } else {
        None
    }
}

fn rect_covers_monitor(wr: &RECT, mon: &RECT) -> bool {
    const TOL: i32 = 2;
    wr.left <= mon.left + TOL
        && wr.top <= mon.top + TOL
        && wr.right >= mon.right - TOL
        && wr.bottom >= mon.bottom - TOL
}

fn rect_overlaps_strip(wr: &RECT, mon: &RECT, strip_top: i32) -> bool {
    wr.bottom > strip_top && wr.top < mon.bottom && wr.right > mon.left && wr.left < mon.right
}

fn is_valid_candidate_window(hwnd: HWND, self_pid: u32, dock_hmon: HMONITOR) -> bool {
    if hwnd.is_invalid() {
        return false;
    }
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return false;
        }
        if is_cloaked(hwnd) {
            return false;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == self_pid {
            return false;
        }
        let cls = get_class_name(hwnd);
        if is_shell_class(&cls) {
            return false;
        }
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let is_tool = (ex_style & WS_EX_TOOLWINDOW.0) != 0;
        let is_app = (ex_style & WS_EX_APPWINDOW.0) != 0;
        if is_tool && !is_app {
            return false;
        }
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
        !hmon.is_invalid() && hmon == dock_hmon
    }
}

fn is_window_fullscreen(hwnd: HWND, mon: &RECT, quns_busy: bool) -> bool {
    let Some(frame) = get_window_frame_rect(hwnd) else {
        return false;
    };
    let mut raw_rect = RECT::default();
    let has_raw = unsafe { GetWindowRect(hwnd, &mut raw_rect).is_ok() };
    let covers_frame = rect_covers_monitor(&frame, mon);
    let covers_raw = has_raw && rect_covers_monitor(&raw_rect, mon);
    if !covers_frame && !covers_raw {
        return false;
    }

    let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) as u32 };
    let has_caption = (style & WS_CAPTION.0) == WS_CAPTION.0;
    let is_zoomed = unsafe { IsZoomed(hwnd).as_bool() };

    if covers_frame && (!is_zoomed || !has_caption || frame.top < mon.top) {
        return true;
    }
    // Some fullscreen browsers/players keep WS_CAPTION + IsZoomed while Windows reports QUNS_BUSY.
    if quns_busy && covers_raw {
        return true;
    }
    false
}

struct OverlapScan {
    self_pid: u32,
    dock_hmon: HMONITOR,
    mon_rect: RECT,
    strip_top: i32,
    found: bool,
}

unsafe extern "system" fn enum_overlap_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let scan = &mut *(lparam.0 as *mut OverlapScan);
    if !IsZoomed(hwnd).as_bool() {
        return BOOL(1);
    }
    if !is_valid_candidate_window(hwnd, scan.self_pid, scan.dock_hmon) {
        return BOOL(1);
    }
    if let Some(frame) = get_window_frame_rect(hwnd) {
        if rect_overlaps_strip(&frame, &scan.mon_rect, scan.strip_top) {
            scan.found = true;
            return BOOL(0);
        }
    }
    BOOL(1)
}

/// Probes fullscreen and dock-strip overlap state for the dock's monitor.
pub fn probe_environment(
    mode: DockMode,
    dock_hmon: HMONITOR,
    mon_rect: RECT,
    strip_h_px: i32,
) -> EnvState {
    if mode == DockMode::Always || mode == DockMode::AutoHide {
        return EnvState::default();
    }

    let quns = unsafe { SHQueryUserNotificationState().ok() };
    let is_d3d_fullscreen = quns == Some(QUNS_RUNNING_D3D_FULL_SCREEN);
    let is_presentation = quns == Some(QUNS_PRESENTATION_MODE);
    let quns_busy = quns == Some(QUNS_BUSY);

    let self_pid = std::process::id();
    let fg = unsafe { GetForegroundWindow() };
    let fg_valid = is_valid_candidate_window(fg, self_pid, dock_hmon);

    let mut is_fullscreen = is_d3d_fullscreen || is_presentation;
    if !is_fullscreen && fg_valid {
        is_fullscreen = is_window_fullscreen(fg, &mon_rect, quns_busy);
    }

    let mut is_overlapping = false;
    if mode == DockMode::Smart && !is_fullscreen {
        let strip_top = mon_rect.bottom.saturating_sub(strip_h_px.max(1));
        if fg_valid {
            if let Some(frame) = get_window_frame_rect(fg) {
                is_overlapping = rect_overlaps_strip(&frame, &mon_rect, strip_top);
            }
        }
        if !is_overlapping {
            let mut scan = OverlapScan {
                self_pid,
                dock_hmon,
                mon_rect,
                strip_top,
                found: false,
            };
            unsafe {
                let _ = EnumWindows(Some(enum_overlap_proc), LPARAM(&mut scan as *mut _ as isize));
            }
            is_overlapping = scan.found;
        }
    }

    EnvState {
        is_d3d_fullscreen,
        is_fullscreen,
        is_overlapping,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_hides_on_overlap_after_grace_and_reveals_with_dwell() {
        let mut tr = VisibilityTracker::new();
        let t0 = Instant::now();
        let env = EnvState {
            is_overlapping: true,
            ..Default::default()
        };

        assert_eq!(tr.tick(t0, DockMode::Smart, env, false, false, false), None);
        assert!(!tr.is_hidden());

        let ev = tr.tick(
            t0 + HIDE_GRACE,
            DockMode::Smart,
            env,
            false,
            false,
            false,
        );
        assert_eq!(
            ev,
            Some(VisibilityEvent {
                hidden: true,
                reason: HideReason::Overlap,
            })
        );

        // Touch hot edge -> waits 110ms before revealing
        let t1 = t0 + HIDE_GRACE + Duration::from_millis(10);
        assert_eq!(tr.tick(t1, DockMode::Smart, env, true, false, false), None);
        assert!(tr.is_hidden());

        let ev2 = tr.tick(
            t1 + DWELL_DEFAULT,
            DockMode::Smart,
            env,
            true,
            false,
            false,
        );
        assert_eq!(
            ev2,
            Some(VisibilityEvent {
                hidden: false,
                reason: HideReason::Visible,
            })
        );
    }

    #[test]
    fn d3d_fullscreen_uses_longer_350ms_dwell() {
        let mut tr = VisibilityTracker::new();
        let t0 = Instant::now();
        let env = EnvState {
            is_d3d_fullscreen: true,
            is_fullscreen: true,
            ..Default::default()
        };

        assert_eq!(tr.tick(t0, DockMode::Fullscreen, env, false, false, false), None);
        assert_eq!(
            tr.tick(t0 + HIDE_GRACE, DockMode::Fullscreen, env, false, false, false),
            Some(VisibilityEvent {
                hidden: true,
                reason: HideReason::Fullscreen,
            })
        );

        let t1 = t0 + HIDE_GRACE + Duration::from_millis(10);
        assert_eq!(tr.tick(t1, DockMode::Fullscreen, env, true, false, false), None);
        // After 110ms still hidden in D3D game mode
        assert_eq!(
            tr.tick(t1 + DWELL_DEFAULT, DockMode::Fullscreen, env, true, false, false),
            None
        );
        assert!(tr.is_hidden());
        // After 350ms reveals
        assert_eq!(
            tr.tick(t1 + DWELL_D3D_GAME, DockMode::Fullscreen, env, true, false, false),
            Some(VisibilityEvent {
                hidden: false,
                reason: HideReason::Visible,
            })
        );
    }

    #[test]
    fn popup_and_always_mode_hold_visible_and_no_spam() {
        let mut tr = VisibilityTracker::new();
        let t0 = Instant::now();
        let env = EnvState {
            is_fullscreen: true,
            is_overlapping: true,
            ..Default::default()
        };

        // Open popup holds dock visible even in AutoHide
        assert_eq!(tr.tick(t0, DockMode::AutoHide, env, false, false, true), None);
        assert_eq!(
            tr.tick(t0 + Duration::from_secs(2), DockMode::AutoHide, env, false, false, true),
            None
        );
        assert!(!tr.is_hidden());

        // Switching to Always keeps visible and clears hide timer
        assert_eq!(
            tr.tick(t0 + Duration::from_secs(3), DockMode::Always, env, false, false, false),
            None
        );
        assert!(!tr.is_hidden());
    }

    #[test]
    fn fullscreen_mode_ignores_non_fullscreen_overlap() {
        let mut tr = VisibilityTracker::new();
        let t0 = Instant::now();
        let env = EnvState {
            is_overlapping: true,
            ..Default::default()
        };

        assert_eq!(
            tr.tick(t0, DockMode::Fullscreen, env, false, false, false),
            None
        );
        assert_eq!(
            tr.tick(
                t0 + Duration::from_secs(5),
                DockMode::Fullscreen,
                env,
                false,
                false,
                false
            ),
            None
        );
        assert!(!tr.is_hidden());
    }
}
