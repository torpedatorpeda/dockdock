use crate::config::{make_app_id, normalize_display_name, AppEntry};
use crate::icons::init_com;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::Win32::Foundation::POINT;
use windows::Win32::System::Com::{
    CoCreateInstance, CoTaskMemFree, IPersistFile, IServiceProvider, CLSCTX_ALL,
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, IFolderView, IFolderView2, IShellBrowser, IShellLinkW, IShellView,
    IShellWindows, SHChangeNotify, SHGetKnownFolderPath, SHParseDisplayName, ShellExecuteW,
    ShellLink, ShellWindows, SID_STopLevelBrowser, CSIDL_DESKTOP, FWF_AUTOARRANGE,
    KF_FLAG_DEFAULT, SHCNE_CREATE, SHCNF_PATHW, SVSI_POSITIONITEM, SWC_DESKTOP,
    SWFO_NEEDDISPATCH,
};
use windows::Win32::UI::Shell::{ILFindLastID, ILFree};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_core::{Interface, GUID, PCWSTR};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallResult {
    pub ok: bool,
    pub method: String,
    pub message: String,
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn should_skip_shortcut(name: &str, path: &str) -> bool {
    let nl = name.to_lowercase();
    let pl = path.to_lowercase();
    let bad_words = [
        "uninstall",
        "удалить",
        "деинсталл",
        "readme",
        "read me",
        "help",
        "справка",
        "manual",
        "documentation",
        "license",
        "changelog",
        "website",
        "visit ",
        "bug report",
        "release notes",
        "check for updates",
        "update ",
    ];
    if bad_words.iter().any(|w| nl.contains(w)) {
        return true;
    }
    if pl.contains("\\administrative tools\\") || pl.contains("\\startup\\") {
        return true;
    }
    false
}

fn resolve_lnk_target_inner(lnk_path: &Path) -> (String, bool) {
    let p_str = lnk_path.to_string_lossy().to_string();
    let wide = to_wide_null(&p_str);
    let com = init_com(COINIT_APARTMENTTHREADED);
    unsafe {
        let Ok(link) = CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER)
        else {
            return (String::new(), com.wrong_mode);
        };
        let Ok(persist) = link.cast::<IPersistFile>() else {
            return (String::new(), com.wrong_mode);
        };
        if persist.Load(PCWSTR(wide.as_ptr()), STGM_READ).is_err() {
            return (String::new(), com.wrong_mode);
        }
        let mut buf = [0u16; 1024];
        if link.GetPath(&mut buf, std::ptr::null_mut(), 0).is_ok() {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            (String::from_utf16_lossy(&buf[..len]), com.wrong_mode)
        } else {
            (String::new(), com.wrong_mode)
        }
    }
}

fn resolve_lnk_target(lnk_path: &Path) -> String {
    let (res, wrong_mode) = resolve_lnk_target_inner(lnk_path);
    if !res.is_empty() || !wrong_mode {
        return res;
    }
    let path_owned = lnk_path.to_path_buf();
    std::thread::spawn(move || resolve_lnk_target_inner(&path_owned).0)
        .join()
        .unwrap_or_default()
}

fn scan_lnk_dir(dir: &Path, out: &mut Vec<AppEntry>, seen: &mut HashSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_lnk_dir(&path, out, seen);
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "lnk" {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .trim();
        if stem.is_empty() {
            continue;
        }
        let path_str = path.to_string_lossy().to_string();
        if should_skip_shortcut(stem, &path_str) {
            continue;
        }
        let name = normalize_display_name(stem);
        let key = name.to_lowercase();
        if seen.contains(&key) {
            continue;
        }

        let target = resolve_lnk_target(&path);
        let tl = target.to_lowercase();
        if tl.contains("unins") || tl.contains("uninst") {
            continue;
        }
        let exe = if !target.is_empty() && tl.ends_with(".exe") {
            Path::new(&target)
                .file_name()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default()
        } else {
            String::new()
        };

        seen.insert(key);
        out.push(AppEntry {
            id: make_app_id(&path_str, &name),
            name,
            path: path_str,
            target,
            exe,
            is_uwp: false,
        });
    }
}

#[derive(Debug, Deserialize)]
struct PsStartApp {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "AppID")]
    app_id: Option<String>,
}

fn scan_uwp_start_apps(out: &mut Vec<AppEntry>, seen: &mut HashSet<String>) {
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $OutputEncoding = [System.Text.Encoding]::UTF8; Get-StartApps | Select-Object Name, AppID | ConvertTo-Json -Compress",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out_bytes) = output else {
        return;
    };
    if !out_bytes.status.success() {
        return;
    }
    let text = String::from_utf8_lossy(&out_bytes.stdout);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }

    let items: Vec<PsStartApp> = if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).unwrap_or_default()
    } else {
        serde_json::from_str::<PsStartApp>(trimmed)
            .map(|x| vec![x])
            .unwrap_or_default()
    };

    for item in items {
        let (Some(raw_name), Some(app_id)) = (item.name, item.app_id) else {
            continue;
        };
        let app_id = app_id.trim();
        let name = normalize_display_name(&raw_name);
        if name.is_empty() || app_id.is_empty() {
            continue;
        }
        // Only add UWP/package entries (ones with '!' or Microsoft Store IDs) that weren't already in .lnk
        if !app_id.contains('!') {
            continue;
        }
        if should_skip_shortcut(&name, app_id) {
            continue;
        }
        let key = name.to_lowercase();
        if seen.contains(&key) {
            continue;
        }
        let path = format!("shell:AppsFolder\\{}", app_id);
        seen.insert(key);
        out.push(AppEntry {
            id: make_app_id(&path, &name),
            name,
            path,
            target: String::new(),
            exe: String::new(),
            is_uwp: true,
        });
    }
}

pub fn discover_installed_apps() -> Vec<AppEntry> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    if let Some(appdata) = std::env::var_os("APPDATA") {
        let user_menu = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");
        scan_lnk_dir(&user_menu, &mut out, &mut seen);
    }

    if let Some(progdata) = std::env::var_os("PROGRAMDATA") {
        let common_menu = PathBuf::from(progdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");
        scan_lnk_dir(&common_menu, &mut out, &mut seen);
    }

    scan_uwp_start_apps(&mut out, &mut seen);

    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

pub fn launch_app(path: &str, as_admin: bool) -> Result<(), String> {
    let target = path.trim();
    if target.is_empty() {
        return Err("Пустой путь запуска".to_string());
    }

    let verb = if as_admin { "runas" } else { "open" };
    let verb_w = to_wide_null(verb);
    let target_w = to_wide_null(target);

    unsafe {
        let res = ShellExecuteW(
            None,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(target_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
        let code = res.0 as isize;
        if code <= 32 {
            return Err(format!("Не удалось запустить (код {code})"));
        }
    }
    Ok(())
}

pub fn launch_uri(uri: &str) -> Result<(), String> {
    launch_app(uri, false)
}

pub fn reveal_in_explorer(path: &str, target: &str) -> Result<(), String> {
    let candidate = if !target.trim().is_empty() && Path::new(target.trim()).exists() {
        target.trim().to_string()
    } else if !path.trim().is_empty()
        && !path.to_lowercase().starts_with("shell:")
        && Path::new(path.trim()).exists()
    {
        path.trim().to_string()
    } else {
        let resolved = if path.to_lowercase().ends_with(".lnk") {
            resolve_lnk_target(Path::new(path))
        } else {
            String::new()
        };
        if !resolved.is_empty() && Path::new(&resolved).exists() {
            resolved
        } else {
            return Err("Не удалось найти расположение файла (возможно, это UWP-приложение)".to_string());
        }
    };

    Command::new("explorer.exe")
        .arg(format!("/select,{}", candidate))
        .spawn()
        .map_err(|e| format!("explorer error: {e}"))?;
    Ok(())
}

fn normalize_match_str(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn find_uninstall_command(name: &str, target: &str, path: &str) -> Option<(String, String)> {
    let norm_name = normalize_match_str(name);
    let target_exe = Path::new(if !target.is_empty() { target } else { path })
        .file_name()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let target_dir = Path::new(if !target.is_empty() { target } else { path })
        .parent()
        .map(|p| p.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let hives: Vec<(winreg::HKEY, &str)> = vec![
        (
            HKEY_CURRENT_USER,
            "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        ),
        (
            HKEY_LOCAL_MACHINE,
            "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        ),
        (
            HKEY_LOCAL_MACHINE,
            "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        ),
    ];

    let mut best_score: i32 = 0;
    let mut best_cmd: Option<(String, String)> = None;

    for (hive, subkey_path) in hives {
        let Ok(root) = RegKey::predef(hive).open_subkey_with_flags(subkey_path, KEY_READ) else {
            continue;
        };
        for key_name in root.enum_keys().flatten() {
            let Ok(sk) = root.open_subkey_with_flags(&key_name, KEY_READ) else {
                continue;
            };
            let display_name: String = sk.get_value("DisplayName").unwrap_or_default();
            if display_name.trim().is_empty() {
                continue;
            }
            let uninstall_str: String = sk.get_value("UninstallString").unwrap_or_default();
            let quiet_str: String = sk.get_value("QuietUninstallString").unwrap_or_default();
            if uninstall_str.trim().is_empty() && quiet_str.trim().is_empty() {
                continue;
            }

            let install_loc: String = sk
                .get_value::<String, _>("InstallLocation")
                .unwrap_or_default()
                .to_lowercase();
            let display_icon: String = sk
                .get_value::<String, _>("DisplayIcon")
                .unwrap_or_default()
                .to_lowercase();
            let norm_disp = normalize_match_str(&display_name);

            let mut score = 0;
            if !norm_name.is_empty() {
                if norm_disp == norm_name {
                    score += 100;
                } else if norm_disp.starts_with(&norm_name) || norm_name.starts_with(&norm_disp) {
                    if norm_name.len() >= 3 && norm_disp.len() >= 3 {
                        score += 75;
                    }
                } else if norm_name.len() >= 4 && norm_disp.contains(&norm_name) {
                    score += 55;
                }
            }
            if !target_exe.is_empty() && target_exe.ends_with(".exe") && display_icon.contains(&target_exe) {
                score += 65;
            }
            if !target_dir.is_empty() && target_dir.len() > 12 {
                if !install_loc.is_empty()
                    && (target_dir.starts_with(&install_loc) || install_loc.starts_with(&target_dir))
                {
                    score += 60;
                }
                if display_icon.contains(&target_dir) {
                    score += 50;
                }
            }

            if score > best_score {
                best_score = score;
                // Prefer interactive UninstallString so the app's own wizard confirms deletion;
                // fall back to QuietUninstallString only when UninstallString is missing.
                let cmd = if !uninstall_str.trim().is_empty() {
                    uninstall_str.trim().to_string()
                } else {
                    quiet_str.trim().to_string()
                };
                best_cmd = Some((display_name, cmd));
            }
        }
    }

    if best_score >= 55 {
        best_cmd
    } else {
        None
    }
}

fn split_command_line(cmd: &str) -> (String, String) {
    let s = cmd.trim();
    if let Some(rest) = s.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return (rest[..end].to_string(), rest[end + 1..].trim().to_string());
        }
    }
    // Check unquoted path ending in .exe
    let lower = s.to_lowercase();
    if let Some(idx) = lower.find(".exe") {
        let end = idx + 4;
        if end == s.len() || s.as_bytes()[end].is_ascii_whitespace() {
            return (s[..end].trim().to_string(), s[end..].trim().to_string());
        }
    }
    if let Some(sp) = s.find(char::is_whitespace) {
        (s[..sp].to_string(), s[sp + 1..].trim().to_string())
    } else {
        (s.to_string(), String::new())
    }
}

pub fn uninstall_app(name: &str, path: &str, target: &str) -> UninstallResult {
    // 1. Direct Registry lookup (UninstallString / QuietUninstallString)
    if let Some((display_name, mut raw_cmd)) = find_uninstall_command(name, target, path) {
        // Normalize msiexec /I{GUID} -> /X{GUID} for actual uninstall
        let lower = raw_cmd.to_lowercase();
        if lower.contains("msiexec") {
            raw_cmd = raw_cmd
                .replace(" /I{", " /X{")
                .replace(" /i{", " /X{")
                .replace(" /I ", " /X ")
                .replace(" /i ", " /X ");
        }

        let (exe, args) = split_command_line(&raw_cmd);
        let exe_w = to_wide_null(&exe);
        let args_w = to_wide_null(&args);
        for verb in ["open", "runas"] {
            let verb_w = to_wide_null(verb);
            unsafe {
                let res = ShellExecuteW(
                    None,
                    PCWSTR(verb_w.as_ptr()),
                    PCWSTR(exe_w.as_ptr()),
                    if args.is_empty() {
                        PCWSTR::null()
                    } else {
                        PCWSTR(args_w.as_ptr())
                    },
                    PCWSTR::null(),
                    SW_SHOWNORMAL,
                );
                if (res.0 as isize) > 32 {
                    return UninstallResult {
                        ok: true,
                        method: "registry".to_string(),
                        message: format!("Запущен деинсталлятор: {display_name}"),
                    };
                }
            }
        }
        // Fallback via cmd /c if ShellExecuteW failed to split exotic args
        let spawned = Command::new("cmd.exe")
            .args(["/C", &raw_cmd])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        if spawned.is_ok() {
            return UninstallResult {
                ok: true,
                method: "registry-cmd".to_string(),
                message: format!("Запущен деинсталлятор: {display_name}"),
            };
        }
    }

    // 2. Fallback: open Windows Settings -> Installed apps (works cleanly for Store/UWP apps)
    if launch_uri("ms-settings:appsfeatures").is_ok() {
        return UninstallResult {
            ok: true,
            method: "settings".to_string(),
            message: format!("Открыты «Установленные приложения» (найди: {name})"),
        };
    }

    // 3. Last resort: invoke winget.exe directly without cmd.exe shell parsing or black console
    let safe_name = name.trim();
    if !safe_name.is_empty() {
        let spawned = Command::new("winget.exe")
            .args(["uninstall", "--name", safe_name, "--interactive"])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        if spawned.is_ok() {
            return UninstallResult {
                ok: true,
                method: "winget".to_string(),
                message: format!("Запущен winget uninstall: {safe_name}"),
            };
        }
    }

    UninstallResult {
        ok: false,
        method: "none".to_string(),
        message: format!("Деинсталлятор для «{name}» не найден"),
    }
}

pub fn get_known_folder_path(folder_id: &GUID) -> Option<PathBuf> {
    unsafe {
        let raw = SHGetKnownFolderPath(folder_id, KF_FLAG_DEFAULT, None).ok()?;
        let s = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        s.map(PathBuf::from).filter(|p| !p.as_os_str().is_empty())
    }
}

fn sanitize_shortcut_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') && !c.is_control())
        .collect();
    cleaned.trim().trim_end_matches('.').trim().to_string()
}

fn save_com_shortcut_inner(
    dest: &Path,
    target_path: &str,
    args: &str,
    work_dir: &str,
    description: &str,
) -> (Result<(), String>, bool) {
    let com = init_com(COINIT_APARTMENTTHREADED);
    let dest_w = to_wide_null(&dest.to_string_lossy());
    let target_w = to_wide_null(target_path);
    let args_w = to_wide_null(args);
    let work_w = to_wide_null(work_dir);
    let desc_w = to_wide_null(description);

    unsafe {
        let link = match CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER)
        {
            Ok(l) => l,
            Err(e) => return (Err(format!("IShellLinkW init failed: {e}")), com.wrong_mode),
        };
        if let Err(e) = link.SetPath(PCWSTR(target_w.as_ptr())) {
            return (Err(format!("SetPath failed: {e}")), com.wrong_mode);
        }
        if !args.is_empty() {
            let _ = link.SetArguments(PCWSTR(args_w.as_ptr()));
        }
        if !work_dir.is_empty() {
            let _ = link.SetWorkingDirectory(PCWSTR(work_w.as_ptr()));
        }
        if !description.is_empty() {
            let _ = link.SetDescription(PCWSTR(desc_w.as_ptr()));
        }
        let persist = match link.cast::<IPersistFile>() {
            Ok(p) => p,
            Err(e) => return (Err(format!("IPersistFile cast failed: {e}")), com.wrong_mode),
        };
        if let Err(e) = persist.Save(PCWSTR(dest_w.as_ptr()), true) {
            return (Err(format!("Save shortcut failed: {e}")), com.wrong_mode);
        }
    }
    (Ok(()), com.wrong_mode)
}

fn save_com_shortcut(
    dest: &Path,
    target_path: &str,
    args: &str,
    work_dir: &str,
    description: &str,
) -> Result<(), String> {
    let (res, wrong_mode) = save_com_shortcut_inner(dest, target_path, args, work_dir, description);
    if res.is_ok() || !wrong_mode {
        return res;
    }
    let dest_o = dest.to_path_buf();
    let target_o = target_path.to_string();
    let args_o = args.to_string();
    let work_o = work_dir.to_string();
    let desc_o = description.to_string();
    std::thread::spawn(move || {
        save_com_shortcut_inner(&dest_o, &target_o, &args_o, &work_o, &desc_o).0
    })
    .join()
    .map_err(|_| "shortcut thread panicked".to_string())?
}

fn query_desktop_folder_view() -> Option<IFolderView> {
    unsafe {
        let shell_windows: IShellWindows =
            CoCreateInstance(&ShellWindows, None, CLSCTX_ALL).ok()?;
        let loc = VARIANT::from(CSIDL_DESKTOP as i32);
        let empty = VARIANT::default();
        let mut hwnd_out: i32 = 0;
        let disp = shell_windows
            .FindWindowSW(&loc, &empty, SWC_DESKTOP, &mut hwnd_out, SWFO_NEEDDISPATCH)
            .ok()?;
        let sp: IServiceProvider = disp.cast().ok()?;
        let browser: IShellBrowser = sp.QueryService(&SID_STopLevelBrowser).ok()?;
        let view: IShellView = browser.QueryActiveShellView().ok()?;
        view.cast().ok()
    }
}

fn has_auto_arrange(fv: &IFolderView) -> bool {
    let Ok(fv2) = fv.cast::<IFolderView2>() else {
        return false;
    };
    unsafe {
        fv2.GetCurrentFolderFlags()
            .map(|flags| (flags & FWF_AUTOARRANGE.0 as u32) != 0)
            .unwrap_or(false)
    }
}

fn is_desktop_auto_arrange_inner() -> (Option<bool>, bool) {
    let com = init_com(COINIT_APARTMENTTHREADED);
    let res = query_desktop_folder_view().map(|fv| has_auto_arrange(&fv));
    (res, com.wrong_mode)
}

fn is_desktop_auto_arrange() -> bool {
    let (res, wrong_mode) = is_desktop_auto_arrange_inner();
    if let Some(flag) = res {
        return flag;
    }
    if !wrong_mode {
        return false;
    }
    std::thread::spawn(|| is_desktop_auto_arrange_inner().0.unwrap_or(false))
        .join()
        .unwrap_or(false)
}

enum PlaceOutcome {
    Placed,
    AutoArrange,
    NotReady,
}

fn try_position_desktop_icon(dest_path: &Path, drop_x: i32, drop_y: i32) -> PlaceOutcome {
    let Some(fv) = query_desktop_folder_view() else {
        return PlaceOutcome::NotReady;
    };
    if has_auto_arrange(&fv) {
        return PlaceOutcome::AutoArrange;
    }
    unsafe {
        let dest_w = to_wide_null(&dest_path.to_string_lossy());
        let mut pidl_full: *mut ITEMIDLIST = std::ptr::null_mut();
        if SHParseDisplayName(PCWSTR(dest_w.as_ptr()), None, &mut pidl_full, 0, None).is_err()
            || pidl_full.is_null()
        {
            return PlaceOutcome::NotReady;
        }
        let child = ILFindLastID(pidl_full as *const _);
        let outcome = if !child.is_null() {
            let pt = POINT {
                x: (drop_x - 36).max(0),
                y: (drop_y - 36).max(0),
            };
            let child_ptrs = [child as *const ITEMIDLIST];
            let pts = [pt];
            if fv
                .SelectAndPositionItems(
                    1,
                    child_ptrs.as_ptr(),
                    Some(pts.as_ptr()),
                    SVSI_POSITIONITEM.0 as u32,
                )
                .is_ok()
            {
                PlaceOutcome::Placed
            } else {
                PlaceOutcome::NotReady
            }
        } else {
            PlaceOutcome::NotReady
        };
        ILFree(Some(pidl_full as *const _));
        outcome
    }
}

fn notify_and_place_shortcut(dest: &Path, drop_x: Option<i32>, drop_y: Option<i32>) -> bool {
    let dest_w = to_wide_null(&dest.to_string_lossy());
    unsafe {
        SHChangeNotify(
            SHCNE_CREATE,
            SHCNF_PATHW,
            Some(dest_w.as_ptr() as *const _),
            None,
        );
    }

    let (Some(x), Some(y)) = (drop_x, drop_y) else {
        return false;
    };

    if is_desktop_auto_arrange() {
        return true;
    }

    let dest_owned = dest.to_path_buf();
    std::thread::spawn(move || {
        let _com = init_com(COINIT_APARTMENTTHREADED);
        for _ in 0..19 {
            match try_position_desktop_icon(&dest_owned, x, y) {
                PlaceOutcome::Placed | PlaceOutcome::AutoArrange => break,
                PlaceOutcome::NotReady => std::thread::sleep(std::time::Duration::from_millis(80)),
            }
        }
    });
    false
}

pub fn create_desktop_shortcut(
    name: &str,
    path: &str,
    target: &str,
    is_uwp: bool,
    drop_x: Option<i32>,
    drop_y: Option<i32>,
) -> Result<String, String> {
    let safe_name = sanitize_shortcut_name(name);
    if safe_name.is_empty() {
        return Err("Пустое имя ярлыка".to_string());
    }
    let desktop = get_known_folder_path(&FOLDERID_Desktop)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Desktop")))
        .ok_or_else(|| "Не удалось определить папку Рабочего стола".to_string())?;
    let dest = desktop.join(format!("{safe_name}.lnk"));
    if dest.exists() {
        return Err(format!("Ярлык «{safe_name}.lnk» уже существует на рабочем столе"));
    }

    let path_t = path.trim();
    let target_t = target.trim();
    let path_lower = path_t.to_lowercase();

    if !is_uwp && path_lower.ends_with(".lnk") && Path::new(path_t).exists() {
        fs::copy(path_t, &dest).map_err(|e| format!("Не удалось скопировать ярлык: {e}"))?;
    } else if is_uwp || path_lower.starts_with("shell:") {
        if path_t.is_empty() {
            return Err("Пустой AppID для UWP-ярлыка".to_string());
        }
        save_com_shortcut(&dest, r"C:\Windows\explorer.exe", path_t, "", &safe_name)?;
    } else {
        let exe_path = if !target_t.is_empty() && Path::new(target_t).exists() {
            target_t
        } else {
            path_t
        };
        if exe_path.is_empty() || !Path::new(exe_path).exists() {
            return Err("Исходный файл приложения не найден".to_string());
        }
        let work_dir = Path::new(exe_path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        save_com_shortcut(&dest, exe_path, "", &work_dir, &safe_name)?;
    }

    let auto_arrange = notify_and_place_shortcut(&dest, drop_x, drop_y);
    let dest_str = dest.to_string_lossy().to_string();
    if auto_arrange {
        Ok(format!(
            "{dest_str} (включено автоупорядочивание рабочего стола)"
        ))
    } else {
        Ok(dest_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_shortcut_name_strips_forbidden_chars() {
        assert_eq!(sanitize_shortcut_name(r#"My:App*?"<>|\/."#), "MyApp");
        assert_eq!(sanitize_shortcut_name("  Zen Browser... "), "Zen Browser");
    }
}
