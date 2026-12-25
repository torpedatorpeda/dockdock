use crate::icons::init_com;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;
use windows::Win32::Foundation::{CloseHandle, FILETIME, LPARAM, S_OK, WPARAM};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eConsole, eRender, AudioSessionStateActive, AudioSessionStateExpired, IAudioSessionControl,
    IAudioSessionControl2, IAudioSessionEnumerator, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::NetworkManagement::IpHelper::{
    FreeMibTable, GetAdaptersAddresses, GetIfTable2, GAA_FLAG_SKIP_ANYCAST,
    GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, IP_ADAPTER_ADDRESSES_LH, MIB_IF_TABLE2,
};
use windows::Win32::Networking::WinSock::AF_UNSPEC;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Com::{
    CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{
    GetProcessTimes, GetSystemTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, PostMessageW, WM_INPUTLANGCHANGEREQUEST,
};
use windows_core::{Interface, PCWSTR, PWSTR};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub cpu_percent: u32,
    pub ram_percent: u32,
    pub uptime_seconds: u64,
    pub lang_code: String,
    pub lang_label: String,
    pub volume_percent: u32,
    pub muted: bool,
    pub net_type: String, // "wifi" | "ethernet" | "offline"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSession {
    pub session_id: String,
    pub pid: u32,
    pub name: String,
    pub exe_name: String,
    pub volume_percent: u32,
    pub muted: bool,
    pub is_active: bool,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessUsage {
    pub name: String,
    pub ram_mb: u64,
    pub pid: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessCpuUsage {
    pub name: String,
    pub cpu_percent: f64,
    pub ram_mb: u64,
    pub pid: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemDetail {
    pub cpu_percent: u32,
    pub cpu_cores: usize,
    pub uptime_seconds: u64,
    pub ram_percent: u32,
    pub ram_used_mb: u64,
    pub ram_total_mb: u64,
    pub disk_label: String,
    pub disk_percent: u32,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub disk_free_gb: f64,
    pub net_type: String,
    pub net_rx_kbps: f64,
    pub net_tx_kbps: f64,
    pub process_count: usize,
    pub top_processes: Vec<ProcessUsage>,
    pub top_cpu_processes: Vec<ProcessCpuUsage>,
}

struct ProcCpuPrev {
    samples: HashMap<(u32, u64), u64>,
    at: Option<Instant>,
    last_top: Vec<ProcessCpuUsage>,
}

fn proc_cpu_state() -> &'static Mutex<ProcCpuPrev> {
    static STATE: OnceLock<Mutex<ProcCpuPrev>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(ProcCpuPrev {
            samples: HashMap::new(),
            at: None,
            last_top: Vec::new(),
        })
    })
}

struct NetPrev {
    rx: u64,
    tx: u64,
    at: Option<Instant>,
    last_rx_kbps: f64,
    last_tx_kbps: f64,
}

fn net_state() -> &'static Mutex<NetPrev> {
    static STATE: OnceLock<Mutex<NetPrev>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(NetPrev {
            rx: 0,
            tx: 0,
            at: None,
            last_rx_kbps: 0.0,
            last_tx_kbps: 0.0,
        })
    })
}

struct CpuPrev {
    idle: u64,
    kernel: u64,
    user: u64,
    last_pct: u32,
}

fn cpu_state() -> &'static Mutex<CpuPrev> {
    static STATE: OnceLock<Mutex<CpuPrev>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(CpuPrev {
            idle: 0,
            kernel: 0,
            user: 0,
            last_pct: 0,
        })
    })
}

fn ft_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn read_cpu_percent() -> u32 {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    let ok = unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() };
    if !ok {
        return 0;
    }

    let i = ft_to_u64(idle);
    let k = ft_to_u64(kernel);
    let u = ft_to_u64(user);

    let Ok(mut prev) = cpu_state().lock() else {
        return 0;
    };

    if prev.kernel == 0 && prev.user == 0 {
        prev.idle = i;
        prev.kernel = k;
        prev.user = u;
        return prev.last_pct;
    }

    let d_idle = i.saturating_sub(prev.idle);
    let d_kernel = k.saturating_sub(prev.kernel);
    let d_user = u.saturating_sub(prev.user);
    let total = d_kernel.saturating_add(d_user);

    prev.idle = i;
    prev.kernel = k;
    prev.user = u;

    if total == 0 {
        return prev.last_pct;
    }
    let busy = total.saturating_sub(d_idle);
    let pct = ((busy * 100) / total).min(100) as u32;
    prev.last_pct = pct;
    pct
}

fn read_ram_percent() -> u32 {
    unsafe {
        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem).is_ok() {
            mem.dwMemoryLoad.min(100)
        } else {
            0
        }
    }
}

fn read_keyboard_lang() -> (String, String) {
    unsafe {
        let fg = GetForegroundWindow();
        let tid = if !fg.is_invalid() {
            GetWindowThreadProcessId(fg, None)
        } else {
            0
        };
        let hkl = GetKeyboardLayout(tid);
        let lang_id = (hkl.0 as usize) & 0xFFFF;
        let primary = lang_id & 0x3FF;
        match primary {
            0x19 => ("ru".to_string(), "РУ".to_string()),
            0x09 => ("en".to_string(), "EN".to_string()),
            0x22 => ("uk".to_string(), "УК".to_string()),
            0x07 => ("de".to_string(), "DE".to_string()),
            0x0C => ("fr".to_string(), "FR".to_string()),
            0x0A => ("es".to_string(), "ES".to_string()),
            0x10 => ("it".to_string(), "IT".to_string()),
            0x15 => ("pl".to_string(), "PL".to_string()),
            _ => ("en".to_string(), "EN".to_string()),
        }
    }
}

pub fn switch_keyboard_layout() -> Result<(), String> {
    unsafe {
        let fg = GetForegroundWindow();
        if !fg.is_invalid() {
            // HKL_NEXT = 1, INPUTLANGCHANGE_FORWARD = 2
            let _ = PostMessageW(Some(fg), WM_INPUTLANGCHANGEREQUEST, WPARAM(2), LPARAM(1));
        }
    }
    Ok(())
}

fn with_audio_endpoint<T, F: FnOnce(&IAudioEndpointVolume) -> windows_core::Result<T>>(
    f: F,
) -> Option<T> {
    let _com = init_com(COINIT_MULTITHREADED);
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
        f(&endpoint).ok()
    }
}

fn read_audio() -> (u32, bool) {
    with_audio_endpoint(|ep| unsafe {
        let level = ep.GetMasterVolumeLevelScalar()?;
        let muted = ep.GetMute()?.as_bool();
        Ok(((level * 100.0).round().clamp(0.0, 100.0) as u32, muted))
    })
    .unwrap_or((50, false))
}

pub fn set_volume(percent: u32) -> Result<(), String> {
    let clamped = (percent.min(100) as f32) / 100.0;
    with_audio_endpoint(|ep| unsafe { ep.SetMasterVolumeLevelScalar(clamped, std::ptr::null()) })
        .ok_or_else(|| "Не удалось изменить громкость".to_string())
}

pub fn toggle_mute() -> Result<bool, String> {
    with_audio_endpoint(|ep| unsafe {
        let cur = ep.GetMute()?.as_bool();
        let next = !cur;
        ep.SetMute(next, std::ptr::null())?;
        Ok(next)
    })
    .ok_or_else(|| "Не удалось переключить звук".to_string())
}

fn with_audio_session_enumerator<T, F: FnOnce(&IAudioSessionEnumerator) -> T>(f: F) -> Option<T> {
    let _com = init_com(COINIT_MULTITHREADED);
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None).ok()?;
        let sessions: IAudioSessionEnumerator = manager.GetSessionEnumerator().ok()?;
        Some(f(&sessions))
    }
}

fn get_process_exe_path_sys(pid: u32) -> String {
    if pid <= 4 {
        return String::new();
    }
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
        let _ = CloseHandle(handle);
        if ok && size > 0 {
            String::from_utf16_lossy(&buf[..size as usize])
        } else {
            String::new()
        }
    }
}

fn get_session_display_name(ctrl: &IAudioSessionControl) -> Option<String> {
    unsafe {
        let raw = ctrl.GetDisplayName().ok()?;
        let text = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        let trimmed = text?.trim().to_string();
        if trimmed.is_empty() || trimmed.starts_with("@%") {
            None
        } else {
            Some(trimmed)
        }
    }
}

fn compute_session_key(is_system: bool, pid: u32, exe_name: &str) -> String {
    if is_system {
        "sys:sounds".to_string()
    } else if !exe_name.is_empty() {
        format!("exe:{exe_name}")
    } else {
        format!("pid:{pid}")
    }
}

pub fn get_audio_sessions() -> Vec<AudioSession> {
    let self_pid = std::process::id();
    let result = with_audio_session_enumerator(|sessions| unsafe {
        let Ok(count) = sessions.GetCount() else {
            return Vec::new();
        };
        let mut grouped: HashMap<String, AudioSession> = HashMap::new();

        for i in 0..count {
            let Ok(ctrl) = sessions.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(state) = ctrl.GetState() else {
                continue;
            };
            if state == AudioSessionStateExpired {
                continue;
            }
            let is_system = ctrl2.IsSystemSoundsSession() == S_OK;
            let pid = if is_system {
                0
            } else {
                ctrl2.GetProcessId().unwrap_or(0)
            };
            if !is_system && pid == self_pid {
                continue;
            }

            let exe_path = if is_system {
                String::new()
            } else {
                get_process_exe_path_sys(pid)
            };
            let exe_name = if is_system {
                "system".to_string()
            } else {
                Path::new(&exe_path)
                    .file_name()
                    .map(|s| s.to_string_lossy().to_lowercase())
                    .unwrap_or_default()
            };
            if exe_name == "dockdock.exe" {
                continue;
            }

            let Ok(simple_vol) = ctrl.cast::<ISimpleAudioVolume>() else {
                continue;
            };
            let volume_percent = simple_vol
                .GetMasterVolume()
                .map(|v| (v * 100.0).round().clamp(0.0, 100.0) as u32)
                .unwrap_or(100);
            let muted = simple_vol
                .GetMute()
                .map(|m| m.as_bool())
                .unwrap_or(false);
            let is_active = state == AudioSessionStateActive;
            let session_id = compute_session_key(is_system, pid, &exe_name);

            let name = if is_system {
                "Системные звуки".to_string()
            } else if !exe_name.is_empty() {
                friendly_process_group(&exe_name)
            } else {
                get_session_display_name(&ctrl).unwrap_or_else(|| format!("PID {pid}"))
            };
            let icon = if is_system || exe_path.is_empty() {
                None
            } else {
                crate::icons::get_icon_for_path(&exe_path)
            };

            if let Some(existing) = grouped.get_mut(&session_id) {
                if is_active && !existing.is_active {
                    existing.pid = pid;
                    existing.volume_percent = volume_percent;
                    existing.muted = muted;
                }
                existing.is_active |= is_active;
                if existing.icon.is_none() {
                    existing.icon = icon;
                }
            } else {
                grouped.insert(
                    session_id.clone(),
                    AudioSession {
                        session_id,
                        pid,
                        name,
                        exe_name,
                        volume_percent,
                        muted,
                        is_active,
                        icon,
                    },
                );
            }
        }

        let mut list: Vec<AudioSession> = grouped.into_values().collect();
        list.sort_by(|a, b| {
            let a_sys = a.session_id == "sys:sounds";
            let b_sys = b.session_id == "sys:sounds";
            a_sys
                .cmp(&b_sys)
                .then_with(|| b.is_active.cmp(&a.is_active))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        list
    });

    result.unwrap_or_default()
}

fn collect_matching_simple_volumes(
    sessions: &IAudioSessionEnumerator,
    target_id: &str,
) -> Vec<(bool, ISimpleAudioVolume)> {
    let self_pid = std::process::id();
    let mut matched = Vec::new();
    unsafe {
        let Ok(count) = sessions.GetCount() else {
            return matched;
        };
        for i in 0..count {
            let Ok(ctrl) = sessions.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(state) = ctrl.GetState() else {
                continue;
            };
            if state == AudioSessionStateExpired {
                continue;
            }
            let is_system = ctrl2.IsSystemSoundsSession() == S_OK;
            let pid = if is_system {
                0
            } else {
                ctrl2.GetProcessId().unwrap_or(0)
            };
            if !is_system && pid == self_pid {
                continue;
            }
            let exe_name = if is_system {
                "system".to_string()
            } else {
                let exe_path = get_process_exe_path_sys(pid);
                Path::new(&exe_path)
                    .file_name()
                    .map(|s| s.to_string_lossy().to_lowercase())
                    .unwrap_or_default()
            };
            if exe_name == "dockdock.exe" {
                continue;
            }
            if compute_session_key(is_system, pid, &exe_name) == target_id {
                if let Ok(simple_vol) = ctrl.cast::<ISimpleAudioVolume>() {
                    matched.push((state == AudioSessionStateActive, simple_vol));
                }
            }
        }
    }
    matched
}

pub fn set_session_volume(session_id: &str, percent: u32) -> Result<(), String> {
    let clamped = (percent.min(100) as f32) / 100.0;
    let applied = with_audio_session_enumerator(|sessions| {
        let targets = collect_matching_simple_volumes(sessions, session_id);
        let mut ok_count = 0usize;
        for (_, vol) in targets {
            if unsafe { vol.SetMasterVolume(clamped, std::ptr::null()).is_ok() } {
                ok_count += 1;
            }
        }
        ok_count
    })
    .unwrap_or(0);

    if applied > 0 {
        Ok(())
    } else {
        Err("Аудиосессия не найдена".to_string())
    }
}

pub fn toggle_session_mute(session_id: &str) -> Result<bool, String> {
    let result = with_audio_session_enumerator(|sessions| {
        let targets = collect_matching_simple_volumes(sessions, session_id);
        if targets.is_empty() {
            return None;
        }
        let reference = targets
            .iter()
            .find(|(active, _)| *active)
            .unwrap_or(&targets[0]);
        let cur = unsafe { reference.1.GetMute().ok()?.as_bool() };
        let next = !cur;
        for (_, vol) in targets {
            let _ = unsafe { vol.SetMute(next, std::ptr::null()) };
        }
        Some(next)
    })
    .flatten();

    result.ok_or_else(|| "Аудиосессия не найдена".to_string())
}

fn read_network_type() -> String {
    const ERROR_BUFFER_OVERFLOW: u32 = 111;
    const ERROR_NO_DATA: u32 = 232;
    const MAX_ADAPTER_BUF: u32 = 2 * 1024 * 1024;
    unsafe {
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
        let mut size: u32 = 16384;
        let mut buf: Vec<u8> = Vec::new();
        let mut ok = false;
        for _ in 0..3 {
            buf = vec![0u8; size as usize];
            let ret = GetAdaptersAddresses(
                AF_UNSPEC.0 as u32,
                flags,
                None,
                Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
                &mut size,
            );
            if ret == 0 {
                ok = true;
                break;
            } else if ret == ERROR_BUFFER_OVERFLOW && size > 0 && size <= MAX_ADAPTER_BUF {
                continue;
            } else if ret == ERROR_NO_DATA {
                return "offline".to_string();
            } else {
                break;
            }
        }
        if !ok || buf.is_empty() {
            return "offline".to_string();
        }

        let mut has_wifi = false;
        let mut has_eth = false;
        let mut ptr = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !ptr.is_null() {
            let ad = &*ptr;
            // IfOperStatusUp == 1
            if ad.OperStatus.0 == 1 {
                match ad.IfType {
                    71 => has_wifi = true, // IF_TYPE_IEEE80211
                    6 => has_eth = true,   // IF_TYPE_ETHERNET_CSMACD
                    _ => {}
                }
            }
            ptr = ad.Next;
        }

        if has_wifi {
            "wifi".to_string()
        } else if has_eth {
            "ethernet".to_string()
        } else {
            "offline".to_string()
        }
    }
}

pub fn get_system_snapshot() -> SystemSnapshot {
    let cpu_percent = read_cpu_percent();
    let ram_percent = read_ram_percent();
    let uptime_seconds = unsafe { GetTickCount64() / 1000 };
    let (lang_code, lang_label) = read_keyboard_lang();
    let (volume_percent, muted) = read_audio();
    let net_type = read_network_type();

    SystemSnapshot {
        cpu_percent,
        ram_percent,
        uptime_seconds,
        lang_code,
        lang_label,
        volume_percent,
        muted,
        net_type,
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn read_ram_detail() -> (u32, u64, u64) {
    unsafe {
        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem).is_ok() {
            let total_mb = mem.ullTotalPhys / (1024 * 1024);
            let avail_mb = mem.ullAvailPhys / (1024 * 1024);
            let used_mb = total_mb.saturating_sub(avail_mb);
            (mem.dwMemoryLoad.min(100), used_mb, total_mb)
        } else {
            (0, 0, 0)
        }
    }
}

fn read_system_disk() -> (String, u32, f64, f64, f64) {
    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    let label = drive.trim().trim_end_matches('\\').to_string();
    let root = format!("{label}\\");
    let root_w: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();

    let mut free_avail: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut total_free: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(root_w.as_ptr()),
            Some(&mut free_avail),
            Some(&mut total_bytes),
            Some(&mut total_free),
        )
        .is_ok()
    };
    if !ok || total_bytes == 0 {
        return (label, 0, 0.0, 0.0, 0.0);
    }
    const GIB: f64 = 1_073_741_824.0;
    let used_bytes = total_bytes.saturating_sub(free_avail);
    let pct = ((used_bytes as f64 * 100.0) / total_bytes as f64)
        .round()
        .clamp(0.0, 100.0) as u32;
    (
        label,
        pct,
        round1(used_bytes as f64 / GIB),
        round1(total_bytes as f64 / GIB),
        round1(free_avail as f64 / GIB),
    )
}

fn read_net_throughput_kbps() -> (f64, f64) {
    let mut rx_total: u64 = 0;
    let mut tx_total: u64 = 0;
    let mut got_table = false;

    unsafe {
        let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table_ptr).is_ok() && !table_ptr.is_null() {
            let table = &*table_ptr;
            let count = table.NumEntries as usize;
            let rows = std::slice::from_raw_parts(table.Table.as_ptr(), count);
            for row in rows {
                // Skip loopback (24), tunnel (131), and non-up adapters; keep Ethernet (6) & Wi-Fi (71).
                if row.OperStatus.0 == 1 && matches!(row.Type, 6 | 71) {
                    rx_total = rx_total.saturating_add(row.InOctets);
                    tx_total = tx_total.saturating_add(row.OutOctets);
                }
            }
            FreeMibTable(table_ptr as *const _);
            got_table = true;
        }
    }
    if !got_table {
        return (0.0, 0.0);
    }

    let now = Instant::now();
    let Ok(mut prev) = net_state().lock() else {
        return (0.0, 0.0);
    };
    let Some(prev_at) = prev.at else {
        prev.rx = rx_total;
        prev.tx = tx_total;
        prev.at = Some(now);
        return (prev.last_rx_kbps, prev.last_tx_kbps);
    };

    let dt = now.saturating_duration_since(prev_at).as_secs_f64();
    if dt < 0.05 {
        return (prev.last_rx_kbps, prev.last_tx_kbps);
    }

    let d_rx = rx_total.saturating_sub(prev.rx);
    let d_tx = tx_total.saturating_sub(prev.tx);
    prev.rx = rx_total;
    prev.tx = tx_total;
    prev.at = Some(now);
    prev.last_rx_kbps = round1((d_rx as f64 / 1024.0) / dt);
    prev.last_tx_kbps = round1((d_tx as f64 / 1024.0) / dt);
    (prev.last_rx_kbps, prev.last_tx_kbps)
}

fn friendly_process_group(exe_name: &str) -> String {
    let lower = exe_name.to_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    match stem {
        "chrome" => "Google Chrome".to_string(),
        "msedge" => "Microsoft Edge".to_string(),
        "firefox" => "Firefox".to_string(),
        "zen" => "Zen Browser".to_string(),
        "msedgewebview2" => "WebView2".to_string(),
        "code" => "VS Code".to_string(),
        "antigravity" => "Antigravity".to_string(),
        "discord" => "Discord".to_string(),
        "telegram" => "Telegram".to_string(),
        "steam" | "steamwebhelper" => "Steam".to_string(),
        "explorer" => "Проводник".to_string(),
        "svchost" => "Службы Windows".to_string(),
        "nvcontainer" | "nvdisplay.container" => "NVIDIA".to_string(),
        "windowsterminal" => "Терминал".to_string(),
        "powershell" | "pwsh" => "PowerShell".to_string(),
        "dockdock" => "dockdock".to_string(),
        "glassquota" => "GlassQuota".to_string(),
        "codex" | "skydive" => "Codex".to_string(),
        "arke" => "Arke".to_string(),
        "bb" => "bb".to_string(),
        "memory compression" => "Memory Compression".to_string(),
        _ => {
            let mut chars = stem.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => exe_name.to_string(),
            }
        }
    }
}

fn finalize_cpu_groups(
    groups: HashMap<String, (f64, u64, u32, f64)>,
) -> Vec<ProcessCpuUsage> {
    let mut ranked: Vec<ProcessCpuUsage> = groups
        .into_iter()
        .map(|(name, (cpu_sum, ws_bytes, pid, _))| ProcessCpuUsage {
            name,
            cpu_percent: round1(cpu_sum.clamp(0.0, 100.0)),
            ram_mb: ws_bytes / (1024 * 1024),
            pid,
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.cpu_percent
            .total_cmp(&a.cpu_percent)
            .then_with(|| b.ram_mb.cmp(&a.ram_mb))
    });
    ranked.truncate(5);
    ranked
}

fn read_processes_summary(cpu_cores: usize) -> (usize, Vec<ProcessUsage>, Vec<ProcessCpuUsage>) {
    let mut process_count: usize = 0;
    let mut ram_groups: HashMap<String, (u64, u32, u64)> = HashMap::new();
    let mut alive_samples: HashMap<(u32, u64), u64> = HashMap::new();
    let mut proc_rows: Vec<(String, u32, u64, u64, u64)> = Vec::new(); // (group, pid, creation, cpu_100ns, ws_bytes)

    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return (0, Vec::new(), Vec::new());
        };
        let mut pe = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut pe).is_ok() {
            loop {
                process_count += 1;
                let pid = pe.th32ProcessID;
                if pid > 4 {
                    if let Ok(proc_h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                        let mut pmc = PROCESS_MEMORY_COUNTERS {
                            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                            ..Default::default()
                        };
                        let mem_ok = K32GetProcessMemoryInfo(
                            proc_h,
                            &mut pmc,
                            std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                        )
                        .as_bool();

                        let mut creation = FILETIME::default();
                        let mut exit = FILETIME::default();
                        let mut kernel = FILETIME::default();
                        let mut user = FILETIME::default();
                        let times_ok = GetProcessTimes(
                            proc_h,
                            &mut creation,
                            &mut exit,
                            &mut kernel,
                            &mut user,
                        )
                        .is_ok();
                        let _ = CloseHandle(proc_h);

                        let ws = if mem_ok { pmc.WorkingSetSize as u64 } else { 0 };
                        let len = pe
                            .szExeFile
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(pe.szExeFile.len());
                        let exe_name = String::from_utf16_lossy(&pe.szExeFile[..len]);
                        let group = friendly_process_group(&exe_name);

                        if ws > 0 {
                            let entry = ram_groups.entry(group.clone()).or_insert((0, pid, 0));
                            entry.0 = entry.0.saturating_add(ws);
                            if ws > entry.2 {
                                entry.1 = pid;
                                entry.2 = ws;
                            }
                        }

                        if times_ok {
                            let creation_u64 = ft_to_u64(creation);
                            let total_cpu = ft_to_u64(kernel).saturating_add(ft_to_u64(user));
                            alive_samples.insert((pid, creation_u64), total_cpu);
                            proc_rows.push((group, pid, creation_u64, total_cpu, ws));
                        }
                    }
                }
                if Process32NextW(snap, &mut pe).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }

    let mut ranked_ram: Vec<ProcessUsage> = ram_groups
        .into_iter()
        .map(|(name, (bytes, pid, _))| ProcessUsage {
            name,
            ram_mb: bytes / (1024 * 1024),
            pid,
        })
        .collect();
    ranked_ram.sort_by(|a, b| b.ram_mb.cmp(&a.ram_mb));
    ranked_ram.truncate(5);

    let now = Instant::now();
    let ranked_cpu = if let Ok(mut prev) = proc_cpu_state().lock() {
        match prev.at {
            None => {
                prev.samples = alive_samples;
                prev.at = Some(now);
                let initial: Vec<ProcessCpuUsage> = ranked_ram
                    .iter()
                    .map(|p| ProcessCpuUsage {
                        name: p.name.clone(),
                        cpu_percent: 0.0,
                        ram_mb: p.ram_mb,
                        pid: p.pid,
                    })
                    .collect();
                prev.last_top = initial.clone();
                initial
            }
            Some(prev_at) => {
                let dt = now.saturating_duration_since(prev_at);
                let wall_100ns = dt.as_nanos() as f64 / 100.0;
                if dt.as_secs_f64() < 0.05 || wall_100ns <= 0.0 {
                    prev.last_top.clone()
                } else {
                    let denom = wall_100ns * (cpu_cores.max(1) as f64);
                    let mut cpu_groups: HashMap<String, (f64, u64, u32, f64)> = HashMap::new();
                    for (group, pid, creation_u64, total_cpu, ws) in proc_rows {
                        let cpu_pct = prev
                            .samples
                            .get(&(pid, creation_u64))
                            .map(|prev_cpu| {
                                let delta = total_cpu.saturating_sub(*prev_cpu);
                                ((delta as f64) / denom) * 100.0
                            })
                            .unwrap_or(0.0);
                        let entry = cpu_groups.entry(group).or_insert((0.0, 0, pid, -1.0));
                        entry.0 += cpu_pct;
                        entry.1 = entry.1.saturating_add(ws);
                        if cpu_pct > entry.3 {
                            entry.2 = pid;
                            entry.3 = cpu_pct;
                        }
                    }
                    prev.samples = alive_samples;
                    prev.at = Some(now);
                    let top = finalize_cpu_groups(cpu_groups);
                    prev.last_top = top.clone();
                    top
                }
            }
        }
    } else {
        Vec::new()
    };

    (process_count, ranked_ram, ranked_cpu)
}

/// Seeds the per-process CPU baseline quietly in the background so the first System panel open
/// immediately shows live CPU percentages.
pub fn seed_proc_cpu_baseline() {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let _ = read_cpu_percent();
    let _ = read_processes_summary(cores);
}

pub fn get_system_detail() -> SystemDetail {
    let cpu_percent = read_cpu_percent();
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let uptime_seconds = unsafe { GetTickCount64() / 1000 };
    let (ram_percent, ram_used_mb, ram_total_mb) = read_ram_detail();
    let (disk_label, disk_percent, disk_used_gb, disk_total_gb, disk_free_gb) = read_system_disk();
    let net_type = read_network_type();
    let (net_rx_kbps, net_tx_kbps) = read_net_throughput_kbps();
    let (process_count, top_processes, top_cpu_processes) = read_processes_summary(cpu_cores);

    SystemDetail {
        cpu_percent,
        cpu_cores,
        uptime_seconds,
        ram_percent,
        ram_used_mb,
        ram_total_mb,
        disk_label,
        disk_percent,
        disk_used_gb,
        disk_total_gb,
        disk_free_gb,
        net_type,
        net_rx_kbps,
        net_tx_kbps,
        process_count,
        top_processes,
        top_cpu_processes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friendly_process_group_merges_browser_helpers() {
        assert_eq!(friendly_process_group("chrome.exe"), "Google Chrome");
        assert_eq!(friendly_process_group("msedgewebview2.exe"), "WebView2");
        assert_eq!(friendly_process_group("steamwebhelper.exe"), "Steam");
        assert_eq!(friendly_process_group("nvcontainer.exe"), "NVIDIA");
    }

    #[test]
    fn finalize_cpu_groups_clamps_rounds_and_sorts() {
        let mut groups = HashMap::new();
        groups.insert("Huge".to_string(), (142.34, 100 * 1024 * 1024, 10, 80.0));
        groups.insert("Neg".to_string(), (-3.0, 50 * 1024 * 1024, 11, -3.0));
        groups.insert("Mid".to_string(), (12.36, 200 * 1024 * 1024, 12, 12.36));
        groups.insert("ZeroBig".to_string(), (0.0, 512 * 1024 * 1024, 13, 0.0));
        groups.insert("Small".to_string(), (1.24, 10 * 1024 * 1024, 14, 1.24));
        groups.insert("Cut".to_string(), (0.0, 1 * 1024 * 1024, 15, 0.0));

        let top = finalize_cpu_groups(groups);
        assert_eq!(top.len(), 5);
        assert_eq!(top[0].name, "Huge");
        assert_eq!(top[0].cpu_percent, 100.0);
        assert_eq!(top[1].name, "Mid");
        assert_eq!(top[1].cpu_percent, 12.4);
        assert_eq!(top[2].name, "Small");
        assert_eq!(top[2].cpu_percent, 1.2);
        assert_eq!(top[3].name, "ZeroBig");
        assert_eq!(top[3].cpu_percent, 0.0);
        assert_eq!(top[4].name, "Neg");
        assert_eq!(top[4].cpu_percent, 0.0);
    }

    #[test]
    fn compute_session_key_distinguishes_system_exe_and_pid() {
        assert_eq!(compute_session_key(true, 0, "system"), "sys:sounds");
        assert_eq!(compute_session_key(false, 123, "chrome.exe"), "exe:chrome.exe");
        assert_eq!(compute_session_key(false, 456, ""), "pid:456");
    }
}

pub fn power_action(action: &str) -> Result<(), String> {
    match action {
        "lock" => {
            Command::new("rundll32.exe")
                .args(["user32.dll,LockWorkStation"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        "sleep" => {
            Command::new("rundll32.exe")
                .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        "restart" => {
            Command::new("shutdown.exe")
                .args(["/r", "/t", "0"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        "shutdown" => {
            Command::new("shutdown.exe")
                .args(["/s", "/t", "0"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        _ => return Err("Неизвестное действие питания".to_string()),
    }
    Ok(())
}
