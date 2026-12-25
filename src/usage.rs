use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Networking::WinHttp::{
    WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen,
    WinHttpOpenRequest, WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData,
    WinHttpReceiveResponse, WinHttpSendRequest, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
    WINHTTP_ADDREQ_FLAG_ADD, WINHTTP_ADDREQ_FLAG_REPLACE, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};
use windows_core::PCWSTR;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QuotaBucket {
    pub has_data: bool,
    pub remaining_percent: f64,
    pub reset_at_unix: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CodexSnapshot {
    pub ok: bool,
    pub plan_type: String,
    pub five_hour: QuotaBucket,
    pub weekly: QuotaBucket,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgySnapshot {
    pub ok: bool,
    pub gemini_5h: QuotaBucket,
    pub gemini_weekly: QuotaBucket,
    pub third_party_5h: QuotaBucket,
    pub third_party_weekly: QuotaBucket,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageSnapshot {
    pub codex: CodexSnapshot,
    pub antigravity: AgySnapshot,
    pub updated_at_unix: i64,
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn parse_rfc3339_utc_to_unix(s: &str) -> Option<i64> {
    // Expected format: "2026-12-28T13:23:14Z" (or fractional seconds)
    let clean = s.trim();
    if clean.len() < 19 {
        return None;
    }
    let y: i64 = clean.get(0..4)?.parse().ok()?;
    let m: i64 = clean.get(5..7)?.parse().ok()?;
    let d: i64 = clean.get(8..10)?.parse().ok()?;
    let hh: i64 = clean.get(11..13)?.parse().ok()?;
    let mm: i64 = clean.get(14..16)?.parse().ok()?;
    let ss: i64 = clean.get(17..19)?.parse().ok()?;

    // Howard Hinnant civil-from-days inverse: days since 1970-01-01
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + hh * 3600 + mm * 60 + ss)
}

fn winhttp_get_json(host: &str, path: &str, access_token: &str, account_id: &str) -> Result<String, String> {
    unsafe {
        let ua = to_wide_null("dockdock/0.8.0");
        let h_session = WinHttpOpen(
            PCWSTR(ua.as_ptr()),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if h_session.is_null() {
            return Err("WinHttpOpen failed".to_string());
        }

        let host_w = to_wide_null(host);
        let h_connect = WinHttpConnect(h_session, PCWSTR(host_w.as_ptr()), 443, 0);
        if h_connect.is_null() {
            let _ = WinHttpCloseHandle(h_session);
            return Err("WinHttpConnect failed".to_string());
        }

        let verb_w = to_wide_null("GET");
        let path_w = to_wide_null(path);
        let h_request = WinHttpOpenRequest(
            h_connect,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_request.is_null() {
            let _ = WinHttpCloseHandle(h_connect);
            let _ = WinHttpCloseHandle(h_session);
            return Err("WinHttpOpenRequest failed".to_string());
        }

        let mut headers = format!(
            "Authorization: Bearer {}\r\nAccept: application/json\r\n",
            access_token
        );
        if !account_id.is_empty() {
            headers.push_str(&format!("ChatGPT-Account-Id: {}\r\n", account_id));
        }
        let headers_w: Vec<u16> = headers.encode_utf16().collect();
        let _ = WinHttpAddRequestHeaders(
            h_request,
            &headers_w,
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
        );

        let sent = WinHttpSendRequest(h_request, None, None, 0, 0, 0);
        if sent.is_err() {
            let _ = WinHttpCloseHandle(h_request);
            let _ = WinHttpCloseHandle(h_connect);
            let _ = WinHttpCloseHandle(h_session);
            return Err("WinHttpSendRequest failed".to_string());
        }

        if WinHttpReceiveResponse(h_request, std::ptr::null_mut()).is_err() {
            let _ = WinHttpCloseHandle(h_request);
            let _ = WinHttpCloseHandle(h_connect);
            let _ = WinHttpCloseHandle(h_session);
            return Err("WinHttpReceiveResponse failed".to_string());
        }

        let mut status: u32 = 0;
        let mut status_size: u32 = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            h_request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut _ as *mut _),
            &mut status_size,
            std::ptr::null_mut(),
        );

        let mut body = Vec::new();
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(h_request, &mut avail).is_err() || avail == 0 {
                break;
            }
            let mut chunk = vec![0u8; avail as usize];
            let mut read: u32 = 0;
            if WinHttpReadData(
                h_request,
                chunk.as_mut_ptr() as *mut _,
                avail,
                &mut read,
            )
            .is_err()
                || read == 0
            {
                break;
            }
            chunk.truncate(read as usize);
            body.extend_from_slice(&chunk);
        }

        let _ = WinHttpCloseHandle(h_request);
        let _ = WinHttpCloseHandle(h_connect);
        let _ = WinHttpCloseHandle(h_session);

        if status < 200 || status >= 300 {
            return Err(format!("HTTP {status}"));
        }

        String::from_utf8(body).map_err(|e| format!("UTF-8 error: {e}"))
    }
}

fn fill_codex_bucket(win: Option<&Value>) -> QuotaBucket {
    let Some(w) = win else {
        return QuotaBucket::default();
    };
    let used = w
        .get("used_percent")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let remaining = (100.0 - used).clamp(0.0, 100.0);

    let reset_at_unix = w
        .get("reset_at")
        .and_then(|v| v.as_i64())
        .or_else(|| {
            w.get("reset_after_seconds")
                .and_then(|v| v.as_i64())
                .map(|s| now_unix() + s)
        });

    QuotaBucket {
        has_data: true,
        remaining_percent: remaining,
        reset_at_unix,
    }
}

pub fn fetch_codex() -> CodexSnapshot {
    let mut snap = CodexSnapshot::default();
    let Some(profile) = std::env::var_os("USERPROFILE") else {
        snap.error = Some("USERPROFILE не найден".to_string());
        return snap;
    };
    let auth_path = PathBuf::from(profile).join(".codex").join("auth.json");
    let Ok(raw_auth) = fs::read_to_string(&auth_path) else {
        snap.error = Some("Нет ~/.codex/auth.json".to_string());
        return snap;
    };
    let Ok(auth_json) = serde_json::from_str::<Value>(&raw_auth) else {
        snap.error = Some("Ошибка чтения auth.json".to_string());
        return snap;
    };

    let access_token = auth_json
        .get("tokens")
        .and_then(|t| t.get("access_token"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let account_id = auth_json
        .get("tokens")
        .and_then(|t| t.get("account_id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    if access_token.is_empty() {
        snap.error = Some("Нет токена Codex".to_string());
        return snap;
    }

    let body = match winhttp_get_json("chatgpt.com", "/backend-api/wham/usage", &access_token, &account_id) {
        Ok(b) => b,
        Err(e) => {
            snap.error = Some(format!("Codex: {e}"));
            return snap;
        }
    };

    let Ok(json) = serde_json::from_str::<Value>(&body) else {
        snap.error = Some("Невалидный JSON Codex".to_string());
        return snap;
    };

    snap.plan_type = json
        .get("plan_type")
        .and_then(|v| v.as_str())
        .unwrap_or("PLUS")
        .to_uppercase();

    if let Some(rl) = json.get("rate_limit") {
        snap.five_hour = fill_codex_bucket(rl.get("primary_window"));
        snap.weekly = fill_codex_bucket(rl.get("secondary_window"));
        snap.ok = snap.five_hour.has_data || snap.weekly.has_data;
    } else {
        snap.error = Some("Нет rate_limit".to_string());
    }
    snap
}

fn find_agy_exe() -> Option<PathBuf> {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let p = PathBuf::from(local).join("agy").join("bin").join("agy.exe");
        if p.exists() {
            return Some(p);
        }
    }
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let p = PathBuf::from(profile)
            .join("AppData")
            .join("Local")
            .join("agy")
            .join("bin")
            .join("agy.exe");
        if p.exists() {
            return Some(p);
        }
    }
    Some(PathBuf::from("agy.exe"))
}

pub fn fetch_antigravity() -> AgySnapshot {
    let mut snap = AgySnapshot::default();
    let Some(exe) = find_agy_exe() else {
        snap.error = Some("agy.exe не найден".to_string());
        return snap;
    };

    let output = Command::new(exe)
        .args(["usage", "--json"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = output else {
        snap.error = Some("Не удалось запустить agy.exe".to_string());
        return snap;
    };
    if !out.status.success() {
        snap.error = Some(format!("agy.exe код {:?}", out.status.code()));
        return snap;
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let Ok(json) = serde_json::from_str::<Value>(text.trim()) else {
        snap.error = Some("Невалидный JSON agy".to_string());
        return snap;
    };

    let Some(groups) = json
        .get("command")
        .and_then(|c| c.get("data"))
        .and_then(|d| d.get("groups"))
        .and_then(|g| g.as_array())
    else {
        snap.error = Some("Нет command.data.groups".to_string());
        return snap;
    };

    for group in groups {
        let gname = group
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();
        let Some(buckets) = group.get("buckets").and_then(|b| b.as_array()) else {
            continue;
        };

        for b in buckets {
            let win = b.get("window").and_then(|v| v.as_str()).unwrap_or("");
            let rem = b
                .get("remaining_fraction")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
                * 100.0;
            let reset_at_unix = b
                .get("reset_time")
                .and_then(|v| v.as_str())
                .and_then(parse_rfc3339_utc_to_unix);

            let bucket = QuotaBucket {
                has_data: true,
                remaining_percent: rem.clamp(0.0, 100.0),
                reset_at_unix,
            };

            if gname.contains("gemini") {
                if win == "5h" {
                    snap.gemini_5h = bucket;
                } else if win == "weekly" {
                    snap.gemini_weekly = bucket;
                }
            } else if gname.contains("claude") || gname.contains("gpt") {
                if win == "5h" {
                    snap.third_party_5h = bucket;
                } else if win == "weekly" {
                    snap.third_party_weekly = bucket;
                }
            }
        }
    }

    snap.ok = snap.gemini_5h.has_data || snap.gemini_weekly.has_data;
    if !snap.ok && snap.error.is_none() {
        snap.error = Some("Пустые группы AGY".to_string());
    }
    snap
}

pub fn fetch_all_usage(prev: Option<&UsageSnapshot>) -> UsageSnapshot {
    let mut codex = fetch_codex();
    let mut antigravity = fetch_antigravity();

    if let Some(p) = prev {
        if !codex.ok && p.codex.ok {
            let err = codex.error;
            codex = p.codex.clone();
            codex.error = err;
        }
        if !antigravity.ok && p.antigravity.ok {
            let err = antigravity.error;
            antigravity = p.antigravity.clone();
            antigravity.error = err;
        }
    }

    UsageSnapshot {
        codex,
        antigravity,
        updated_at_unix: now_unix(),
    }
}
