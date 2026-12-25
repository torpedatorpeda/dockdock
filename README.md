# dockdock

**English** | [Русский](README.ru.md)

A lightweight floating desktop dock for Windows 11 built with **Tauri 2 + Rust + Win32 API**, styled with **Material 3 Expressive** opaque tonal surfaces.

## Screenshots

| Dark · Sapphire (`AI Usage`) | Light · Terracotta (`System` — Top by CPU) |
| :---: | :---: |
| ![AI Usage dark Sapphire](docs/screenshots/dock-ai-usage-dark.png) | ![System monitor light Terracotta](docs/screenshots/system-monitor-light.png) |
| **Dark · Iris (`Per-app Volume Mixer`)** | **Light · Sage (`Settings & EN / RU`)** |
| ![Volume mixer dark Iris](docs/screenshots/volume-mixer-dark.png) | ![Settings light Sage](docs/screenshots/settings-light.png) |

## Features (v0.8.0)

- **Full `EN / RU` localization:** auto-detects Windows UI language on first launch (`GetUserDefaultUILanguage`), live toggle in Settings updates the entire interface and system tray menu immediately without restarting.
- **Material 3 Expressive design:** 4 dynamic palettes (`blue` Sapphire, `sage` Sage, `clay` Terracotta, `iris` Lavender), Dark & Light themes, and two size presets (`compact` / `glass`).
- **Windows taskbar replacement:** hides `Shell_TrayWnd` and `Shell_SecondaryTrayWnd` with guaranteed restoration on normal exit, panic hook, and emergency hotkey. Can be toggled live from Settings.
- **Start Menu & `Win` key interception:** fast discovery of `.lnk` and UWP apps, pinning, drag-and-drop into favorites or directly onto the desktop at exact drop coordinates (`IFolderView`), and app uninstall. `Win+<key>` shortcuts continue to work normally.
- **Background apps (`^`):** live open windows and notification area (`NotifyIconSettings`) entries with minimize/restore toggling and clean close (`WM_CLOSE` first).
- **Smart auto-hide:** `smart`, `fullscreen`, `autohide`, and `always` modes; hides automatically for fullscreen games/videos (D3D, F11, HTML5 fullscreen) and overlapping windows; reveals on bottom-edge hover.
- **Stacked dual widget (`AI Usage` ↔ `System`):** one right-side capsule with 2 vertical indicator dots. Scroll the mouse wheel or click a dot to switch between AI Usage quotas and live system telemetry; click the capsule to expand.
- **System Monitor:** CPU usage, core count, and **top 5 processes by CPU** (`GetProcessTimes`, click the Processor card); RAM usage and **top 5 processes by memory** (click the Memory card); system drive space; network throughput (Rx/Tx); uptime.
- **Per-app Volume Mixer:** master volume plus individual app sliders and mute toggles directly in the Control Center via Core Audio (`IAudioSessionManager2`), grouped by executable with a separate System Sounds row.
- **Dedicated Settings panel:** language, palettes, theme, size, visibility mode, default widget, taskbar replacement toggle, `Win` key interception toggle, autostart toggle (**off by default**), quick access to Windows Settings & config directory, and emergency exit reference.

## Hotkeys & CLI Flags

| Shortcut / Flag | Action |
| --- | --- |
| `Ctrl + Alt + Shift + Q` | Emergency exit: remove `Win` hook and restore the Windows taskbar |
| `Win` | Open / close the dockdock Start Menu (when interception is enabled) |
| Mouse wheel on right widget | Switch between `AI Usage` and `System` |
| `dockdock.exe --no-replace` | Launch without hiding the Windows taskbar or intercepting `Win` |
| `dockdock.exe --restore-taskbar` | Immediately restore the Windows taskbar and exit |

## Installation

Download from the [Releases](../../releases) page:

- **`dockdock-0.8.0-setup.exe`** — per-user Inno Setup 6 installer (no admin rights required; English/Russian wizard; optional desktop shortcut and autostart, both unchecked by default; automatically runs `--restore-taskbar` on uninstall).
- **`dockdock-0.8.0-win64-portable.zip`** — portable archive (`dockdock.exe`, `README.md`, `README.ru.md`, `LICENSE`).

Configuration is saved atomically to `%APPDATA%\dockdock\config.json`.

> **Tip:** Press `Ctrl + Alt + Shift + Q` at any time if you want to exit dockdock and restore the default Windows taskbar immediately.

## Build from Source

Requirements: Windows 11, Rust (MSVC toolchain), WebView2 Runtime.

```powershell
cargo build --release --locked
```

The release binary is written to `target\release\dockdock.exe`.

To run checks and unit tests:

```powershell
cargo check --locked
cargo test --locked
```

## Build the Installer & Portable Archive

Install **Inno Setup 6** (optional — required only for the Setup `.exe`), then run:

```powershell
.\installer\build-installer.ps1
```

The script builds the release binary, packages `dist\dockdock-0.8.0-win64-portable.zip`, and creates `installer\output\dockdock-0.8.0-setup.exe` when `ISCC.exe` is available.

## Project Structure

```text
dockdock/
├── src/                    # Rust / Win32 API / Tauri IPC backend
│   ├── main.rs             # Entry point, IPC commands, tray icon, hit-test loop
│   ├── config.rs           # DockConfig, Language (EN/RU), palettes, atomic persistence
│   ├── taskbar.rs          # Windows taskbar hide/restore and Ctrl+Alt+Shift+Q
│   ├── win_key.rs          # Low-level standalone Win key hook (WH_KEYBOARD_LL)
│   ├── visibility.rs       # Smart hide (fullscreen / overlap / autohide)
│   ├── windows_list.rs     # Open windows and tray-only processes
│   ├── apps.rs             # App discovery, launch, uninstall, desktop shortcuts
│   ├── icons.rs            # Icon extraction & cache, RAII COM guard
│   ├── system.rs           # CPU/RAM/Disk/Net, top processes, Core Audio mixer
│   └── usage.rs            # AI Usage polling (Codex / Antigravity)
├── ui/                     # WebView2 frontend (HTML / CSS / JS, zero bundler)
├── docs/screenshots/       # Interface screenshots for README
├── capabilities/           # Tauri permissions
├── icons/                  # Application icons
├── installer/              # Inno Setup 6 script and packaging script
├── .github/workflows/      # GitHub Actions release workflow
├── Cargo.toml
├── tauri.conf.json
├── LICENSE
├── README.md
└── README.ru.md
```

## License

Released under the [MIT License](LICENSE).
