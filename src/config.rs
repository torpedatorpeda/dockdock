use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub exe: String,
    #[serde(default)]
    pub is_uwp: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Palette {
    #[default]
    Blue,
    Sage,
    Clay,
    Iris,
}

impl Palette {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "blue" => Some(Self::Blue),
            "sage" => Some(Self::Sage),
            "clay" => Some(Self::Clay),
            "iris" => Some(Self::Iris),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DockMode {
    #[default]
    Smart,
    Fullscreen,
    AutoHide,
    Always,
}

impl DockMode {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "smart" => Some(Self::Smart),
            "fullscreen" => Some(Self::Fullscreen),
            "autohide" | "auto-hide" | "auto_hide" => Some(Self::AutoHide),
            "always" => Some(Self::Always),
            _ => None,
        }
    }
}

fn deserialize_palette<'de, D>(deserializer: D) -> Result<Palette, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(val
        .as_ref()
        .and_then(|v| v.as_str())
        .and_then(Palette::parse)
        .unwrap_or_default())
}

fn deserialize_theme<'de, D>(deserializer: D) -> Result<ThemeMode, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(val
        .as_ref()
        .and_then(|v| v.as_str())
        .and_then(ThemeMode::parse)
        .unwrap_or_default())
}

fn deserialize_dock_mode<'de, D>(deserializer: D) -> Result<DockMode, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(val
        .as_ref()
        .and_then(|v| v.as_str())
        .and_then(DockMode::parse)
        .unwrap_or_default())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ActiveWidget {
    #[default]
    Usage,
    Sys,
}

impl ActiveWidget {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "usage" => Some(Self::Usage),
            "sys" | "system" => Some(Self::Sys),
            _ => None,
        }
    }
}

fn deserialize_active_widget<'de, D>(deserializer: D) -> Result<ActiveWidget, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(val
        .as_ref()
        .and_then(|v| v.as_str())
        .and_then(ActiveWidget::parse)
        .unwrap_or_default())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Ru,
    En,
}

impl Language {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "ru" => Some(Self::Ru),
            "en" => Some(Self::En),
            _ => None,
        }
    }
}

pub fn detect_system_language() -> Language {
    // SAFETY: GetUserDefaultUILanguage takes no arguments and returns a LANGID.
    let lang_id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    if (lang_id & 0x3FF) == 0x19 {
        Language::Ru
    } else {
        Language::En
    }
}

fn deserialize_language<'de, D>(deserializer: D) -> Result<Language, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(val
        .as_ref()
        .and_then(|v| v.as_str())
        .and_then(Language::parse)
        .unwrap_or_default())
}

fn deserialize_default_false<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(val.as_ref().and_then(|v| v.as_bool()).unwrap_or(false))
}

fn default_size_mode() -> String {
    "compact".to_string()
}

fn default_true() -> bool {
    true
}

fn deserialize_default_true<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(val.as_ref().and_then(|v| v.as_bool()).unwrap_or(true))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockConfig {
    #[serde(default)]
    pub pinned_dock: Vec<AppEntry>,
    #[serde(default)]
    pub pinned_start: Vec<AppEntry>,
    #[serde(default = "default_size_mode")]
    pub size_mode: String,
    #[serde(default, deserialize_with = "deserialize_palette")]
    pub palette: Palette,
    #[serde(default, deserialize_with = "deserialize_theme")]
    pub theme: ThemeMode,
    #[serde(default, deserialize_with = "deserialize_dock_mode")]
    pub dock_mode: DockMode,
    #[serde(default = "default_true", deserialize_with = "deserialize_default_true")]
    pub intercept_win_key: bool,
    #[serde(default, deserialize_with = "deserialize_active_widget")]
    pub active_widget: ActiveWidget,
    #[serde(default = "default_true", deserialize_with = "deserialize_default_true")]
    pub replace_taskbar: bool,
    #[serde(default, deserialize_with = "deserialize_default_false")]
    pub autostart: bool,
    #[serde(default, deserialize_with = "deserialize_language")]
    pub language: Language,
}

#[derive(Debug, Deserialize)]
struct GlassDockConfig {
    #[serde(default)]
    apps: Vec<GlassDockApp>,
}

#[derive(Debug, Deserialize)]
struct GlassDockApp {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    target: String,
    #[serde(default)]
    exe: String,
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("dockdock").join("config.json")
}

pub fn glass_dock_config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("glass-dock").join("config.json")
}

pub fn normalize_display_name(name: &str) -> String {
    let trimmed = name.trim();
    match trimmed.to_lowercase().as_str() {
        "arke" => "Arke".to_string(),
        "zen" => "Zen".to_string(),
        "skydive" => "Codex".to_string(),
        _ => trimmed.to_string(),
    }
}

pub fn make_app_id(path: &str, name: &str) -> String {
    // Simple deterministic FNV-1a 64-bit hash -> hex string
    let mut hash: u64 = 0xcbf29ce484222325;
    let key = format!("{}|{}", path.to_lowercase(), name.to_lowercase());
    for b in key.bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

fn import_from_glass_dock() -> Vec<AppEntry> {
    let gd_path = glass_dock_config_path();
    let Ok(raw) = fs::read_to_string(&gd_path) else {
        return Vec::new();
    };
    let Ok(gd) = serde_json::from_str::<GlassDockConfig>(&raw) else {
        return Vec::new();
    };

    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for app in gd.apps {
        if app.path.trim().is_empty() {
            continue;
        }
        let is_uwp = app.path.to_lowercase().starts_with("shell:appsfolder\\");
        let name = normalize_display_name(&app.name);
        let id = if !app.id.trim().is_empty() {
            app.id
        } else {
            make_app_id(&app.path, &name)
        };
        if !seen.insert(app.path.to_lowercase()) {
            continue;
        }
        let exe = if !app.exe.trim().is_empty() {
            app.exe.to_lowercase()
        } else if !app.target.trim().is_empty() {
            std::path::Path::new(&app.target)
                .file_name()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default()
        } else {
            std::path::Path::new(&app.path)
                .file_name()
                .filter(|s| s.to_string_lossy().to_lowercase().ends_with(".exe"))
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default()
        };

        result.push(AppEntry {
            id,
            name,
            path: app.path,
            target: app.target,
            exe,
            is_uwp,
        });
    }
    result
}

pub fn load_config() -> DockConfig {
    let path = config_path();
    let file_exists = path.exists();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<DockConfig>(&raw) {
            return cfg;
        }
    }

    let pinned_dock = import_from_glass_dock();
    let language = if file_exists {
        Language::Ru
    } else {
        detect_system_language()
    };
    let cfg = DockConfig {
        pinned_dock,
        pinned_start: Vec::new(),
        size_mode: default_size_mode(),
        palette: Palette::default(),
        theme: ThemeMode::default(),
        dock_mode: DockMode::default(),
        intercept_win_key: true,
        active_widget: ActiveWidget::default(),
        replace_taskbar: true,
        autostart: false,
        language,
    };
    let _ = save_config(&cfg);
    cfg
}

static SAVE_FILE_LOCK: Mutex<()> = Mutex::new(());

pub fn save_config(cfg: &DockConfig) -> Result<(), String> {
    let _guard = SAVE_FILE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create config dir failed: {e}"))?;
    }
    let raw = serde_json::to_string_pretty(cfg).map_err(|e| format!("serialize config: {e}"))?;
    let tmp_path = path.with_extension("json.tmp");
    {
        let mut file = fs::File::create(&tmp_path)
            .map_err(|e| format!("create temp config failed: {e}"))?;
        file.write_all(raw.as_bytes())
            .map_err(|e| format!("write temp config failed: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("sync temp config failed: {e}"))?;
    }
    if let Err(e) = fs::rename(&tmp_path, &path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("replace config failed: {e}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_config_without_appearance_uses_defaults() {
        let raw = r#"{"pinned_dock":[],"pinned_start":[],"size_mode":"glass"}"#;
        let cfg: DockConfig = serde_json::from_str(raw).expect("valid legacy config");
        assert_eq!(cfg.size_mode, "glass");
        assert_eq!(cfg.palette, Palette::Blue);
        assert_eq!(cfg.theme, ThemeMode::Dark);
        assert_eq!(cfg.dock_mode, DockMode::Smart);
        assert!(cfg.intercept_win_key);
        assert_eq!(cfg.active_widget, ActiveWidget::Usage);
        assert!(cfg.replace_taskbar);
        assert!(!cfg.autostart);
        assert_eq!(cfg.language, Language::Ru);
    }

    #[test]
    fn unknown_palette_and_theme_fall_back_safely() {
        let raw = r#"{"pinned_dock":[],"palette":"neon","theme":42,"dock_mode":"invalid","intercept_win_key":"yes","active_widget":"bad","replace_taskbar":123,"autostart":"true","language":"de"}"#;
        let cfg: DockConfig = serde_json::from_str(raw).expect("forgiving config parse");
        assert_eq!(cfg.palette, Palette::Blue);
        assert_eq!(cfg.theme, ThemeMode::Dark);
        assert_eq!(cfg.dock_mode, DockMode::Smart);
        assert_eq!(cfg.size_mode, "compact");
        assert!(cfg.intercept_win_key);
        assert_eq!(cfg.active_widget, ActiveWidget::Usage);
        assert!(cfg.replace_taskbar);
        assert!(!cfg.autostart);
        assert_eq!(cfg.language, Language::Ru);
    }

    #[test]
    fn valid_palette_and_theme_roundtrip() {
        let raw = r#"{"palette":"iris","theme":"light","dock_mode":"autohide","intercept_win_key":false,"active_widget":"sys","replace_taskbar":false,"autostart":true,"language":"en"}"#;
        let cfg: DockConfig = serde_json::from_str(raw).expect("valid appearance fields");
        assert_eq!(cfg.palette, Palette::Iris);
        assert_eq!(cfg.theme, ThemeMode::Light);
        assert_eq!(cfg.dock_mode, DockMode::AutoHide);
        assert!(!cfg.intercept_win_key);
        assert_eq!(cfg.active_widget, ActiveWidget::Sys);
        assert!(!cfg.replace_taskbar);
        assert!(cfg.autostart);
        assert_eq!(cfg.language, Language::En);
        let serialized = serde_json::to_string(&cfg).expect("serialize config");
        assert!(serialized.contains("\"palette\":\"iris\""));
        assert!(serialized.contains("\"theme\":\"light\""));
        assert!(serialized.contains("\"dock_mode\":\"autohide\""));
        assert!(serialized.contains("\"intercept_win_key\":false"));
        assert!(serialized.contains("\"active_widget\":\"sys\""));
        assert!(serialized.contains("\"replace_taskbar\":false"));
        assert!(serialized.contains("\"autostart\":true"));
        assert!(serialized.contains("\"language\":\"en\""));
    }
}
