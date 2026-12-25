use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use windows::Win32::Foundation::{HWND, RPC_E_CHANGED_MODE, SIZE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC,
    BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, DrawIconEx, GetIconInfo, HICON, ICONINFO, DI_NORMAL,
};
use windows_core::PCWSTR;

/// Balances `CoInitializeEx` with `CoUninitialize` only when this call returned `S_OK`/`S_FALSE`.
/// When `RPC_E_CHANGED_MODE` is returned, the thread is already initialized in another apartment
/// and must not be uninitialized by this guard.
pub(crate) struct ComGuard {
    should_uninit: bool,
    pub(crate) wrong_mode: bool,
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            // SAFETY: Matches a preceding S_OK/S_FALSE CoInitializeEx call on this same thread.
            unsafe {
                CoUninitialize();
            }
        }
    }
}

pub(crate) fn init_com(coinit: COINIT) -> ComGuard {
    // SAFETY: Initializing COM for the current thread with the requested apartment model.
    let hr = unsafe { CoInitializeEx(None, coinit) };
    ComGuard {
        should_uninit: hr.is_ok(),
        wrong_mode: hr == RPC_E_CHANGED_MODE,
    }
}

fn mem_cache() -> &'static Mutex<HashMap<String, String>> {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn disk_cache_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("dockdock").join("icons");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn hash_key(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", h)
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn encode_bgra_to_png_data_uri(bgra: &[u8], width: u32, height: u32) -> Option<String> {
    if width == 0 || height == 0 || bgra.len() < (width * height * 4) as usize {
        return None;
    }

    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    let mut any_alpha_nonzero = false;
    for chunk in bgra.chunks_exact(4) {
        if chunk[3] != 0 {
            any_alpha_nonzero = true;
            break;
        }
    }

    // Some legacy icons return all-zero alpha channel in DIB bits.
    let mut any_color_nonzero = false;
    for chunk in bgra.chunks_exact(4) {
        let b = chunk[0];
        let g = chunk[1];
        let r = chunk[2];
        let a = chunk[3];
        if r != 0 || g != 0 || b != 0 {
            any_color_nonzero = true;
        }
        let final_a = if any_alpha_nonzero { a } else if r != 0 || g != 0 || b != 0 { 255 } else { 0 };
        rgba.push(r);
        rgba.push(g);
        rgba.push(b);
        rgba.push(final_a);
    }

    if !any_alpha_nonzero && !any_color_nonzero {
        return None;
    }

    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&rgba).ok()?;
    }

    Some(format!("data:image/png;base64,{}", BASE64.encode(&out)))
}

unsafe fn hbitmap_to_png_data_uri(hbm: HBITMAP) -> Option<String> {
    let mut bm = BITMAP::default();
    let got = GetObjectW(
        hbm.into(),
        std::mem::size_of::<BITMAP>() as i32,
        Some(&mut bm as *mut _ as *mut _),
    );
    if got == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
        return None;
    }

    let w = bm.bmWidth as u32;
    let h = bm.bmHeight as u32;
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32), // top-down
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut pixels = vec![0u8; (w * h * 4) as usize];
    let hdc = GetDC(Some(HWND::default()));
    if hdc.is_invalid() {
        return None;
    }
    let lines = GetDIBits(
        hdc,
        hbm,
        0,
        h,
        Some(pixels.as_mut_ptr() as *mut _),
        &mut bmi,
        DIB_RGB_COLORS,
    );
    ReleaseDC(Some(HWND::default()), hdc);

    if lines == 0 {
        return None;
    }

    encode_bgra_to_png_data_uri(&pixels, w, h)
}

pub fn hicon_to_png_data_uri(hicon: HICON, size: i32, destroy_after: bool) -> Option<String> {
    if hicon.is_invalid() {
        return None;
    }
    unsafe {
        let screen_dc = GetDC(Some(HWND::default()));
        if screen_dc.is_invalid() {
            if destroy_after {
                let _ = DestroyIcon(hicon);
            }
            return None;
        }
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        if mem_dc.is_invalid() {
            ReleaseDC(Some(HWND::default()), screen_dc);
            if destroy_after {
                let _ = DestroyIcon(hicon);
            }
            return None;
        }
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let dib = windows::Win32::Graphics::Gdi::CreateDIBSection(
            Some(screen_dc),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits,
            None,
            0,
        );
        let res = if let Ok(hbm) = dib {
            if !bits.is_null() {
                let len = (size * size * 4) as usize;
                std::ptr::write_bytes(bits as *mut u8, 0, len);
                let old = windows::Win32::Graphics::Gdi::SelectObject(mem_dc, hbm.into());
                let _ = DrawIconEx(mem_dc, 0, 0, hicon, size, size, 0, None, DI_NORMAL);
                windows::Win32::Graphics::Gdi::SelectObject(mem_dc, old);

                // Fallback check via ICONINFO if DrawIconEx gave empty alpha
                let slice = std::slice::from_raw_parts(bits as *const u8, len);
                let encoded = encode_bgra_to_png_data_uri(slice, size as u32, size as u32);
                let _ = DeleteObject(hbm.into());
                encoded
            } else {
                let _ = DeleteObject(hbm.into());
                None
            }
        } else {
            let mut ii = ICONINFO::default();
            let out = if GetIconInfo(hicon, &mut ii).is_ok() {
                let enc = if !ii.hbmColor.is_invalid() {
                    hbitmap_to_png_data_uri(ii.hbmColor)
                } else {
                    None
                };
                if !ii.hbmColor.is_invalid() {
                    let _ = DeleteObject(ii.hbmColor.into());
                }
                if !ii.hbmMask.is_invalid() {
                    let _ = DeleteObject(ii.hbmMask.into());
                }
                enc
            } else {
                None
            };
            out
        };

        let _ = DeleteDC(mem_dc);
        ReleaseDC(Some(HWND::default()), screen_dc);
        if destroy_after {
            let _ = DestroyIcon(hicon);
        }
        res
    }
}

fn extract_shell_icon_inner(parsing_name: &str, px: i32) -> (Option<String>, bool) {
    let wide = to_wide_null(parsing_name);
    let com = init_com(COINIT_APARTMENTTHREADED);
    unsafe {
        let factory: IShellItemImageFactory =
            match SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) {
                Ok(f) => f,
                Err(_) => return (None, com.wrong_mode),
            };

        let size = SIZE { cx: px, cy: px };
        let hbm = match factory
            .GetImage(size, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
            .or_else(|_| factory.GetImage(size, SIIGBF_ICONONLY))
            .or_else(|_| factory.GetImage(size, SIIGBF_BIGGERSIZEOK))
        {
            Ok(b) => b,
            Err(_) => return (None, com.wrong_mode),
        };

        let res = hbitmap_to_png_data_uri(hbm);
        let _ = DeleteObject(hbm.into());
        (res, com.wrong_mode)
    }
}

fn extract_shell_icon_raw(parsing_name: &str, px: i32) -> Option<String> {
    let (res, wrong_mode) = extract_shell_icon_inner(parsing_name, px);
    if res.is_some() || !wrong_mode {
        return res;
    }
    // Retry once on a fresh STA thread if the caller thread was already bound to MTA.
    let name_owned = parsing_name.to_string();
    std::thread::spawn(move || extract_shell_icon_inner(&name_owned, px).0)
        .join()
        .ok()
        .flatten()
}

pub fn get_icon_for_path(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return None;
    }
    let key = trimmed.to_lowercase();

    if let Ok(cache) = mem_cache().lock() {
        if let Some(hit) = cache.get(&key) {
            return Some(hit.clone());
        }
    }

    let disk_file = disk_cache_dir().join(format!("{}.png", hash_key(&key)));
    if disk_file.exists() {
        if let Ok(bytes) = fs::read(&disk_file) {
            if bytes.len() > 64 {
                let uri = format!("data:image/png;base64,{}", BASE64.encode(&bytes));
                if let Ok(mut cache) = mem_cache().lock() {
                    cache.insert(key, uri.clone());
                }
                return Some(uri);
            }
        }
    }

    let extracted = extract_shell_icon_raw(trimmed, 64);

    if let Some(ref uri) = extracted {
        if let Some(b64) = uri.strip_prefix("data:image/png;base64,") {
            if let Ok(raw) = BASE64.decode(b64) {
                let _ = fs::write(&disk_file, raw);
            }
        }
        // Only cache positive hits so transient shell/file failures can recover on retry.
        if let Ok(mut cache) = mem_cache().lock() {
            cache.insert(key, uri.clone());
        }
    }

    extracted
}
