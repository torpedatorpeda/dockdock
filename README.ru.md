# dockdock

[English](README.md) | **Русский**

Лёгкая плавающая панель задач (док) для Windows 11 на базе **Tauri 2 + Rust + Win32 API** в стиле **Material 3 Expressive**.

## Скриншоты

| Тёмная · Сапфир (`AI Usage`) | Светлая · Терракота (`Система` — топ по ЦП) |
| :---: | :---: |
| ![AI Usage тёмная Сапфир](docs/screenshots/dock-ai-usage-dark.png) | ![Системный монитор светлая Терракота](docs/screenshots/system-monitor-light.png) |
| **Тёмная · Лаванда (Миксер громкости)** | **Светлая · Шалфей (Настройки и `EN / RU`)** |
| ![Миксер тёмная Лаванда](docs/screenshots/volume-mixer-dark.png) | ![Настройки светлая Шалфей](docs/screenshots/settings-light.png) |

## Возможности v0.8.0

- **Полная локализация `EN / RU`:** при первом запуске язык определяется автоматически по интерфейсу Windows (`GetUserDefaultUILanguage`), переключатель в Настройках мгновенно переводит весь UI и меню системного трея без перезапуска.
- **Оформление Material 3 Expressive:** 4 цветовые палитры (`blue` Сапфир, `sage` Шалфей, `clay` Терракота, `iris` Лаванда), тёмная и светлая темы, размеры `compact` и `glass`.
- **Замена панели задач Windows:** скрывает `Shell_TrayWnd` и `Shell_SecondaryTrayWnd` с гарантированным возвратом при выходе, панике и по аварийному сочетанию клавиш. Режим замены можно включать и выключать на лету.
- **Меню «Пуск» и перехват клавиши `Win`:** быстрый поиск по `.lnk` и UWP-приложениям, закрепление, перетаскивание (drag-and-drop) в избранное и на рабочий стол с позиционированием ярлыка через `IFolderView`, удаление приложений. Все комбинации `Win+<клавиша>` сохраняются.
- **Фоновые программы (`^`):** открытые окна и процессы из области уведомлений (`NotifyIconSettings`) с корректным переключением/сворачиванием активного окна и закрытием.
- **Умное скрытие дока:** режимы `smart`, `fullscreen`, `autohide`, `always`; автоскрытие в играх, фильмах (F11 / HTML5 fullscreen) и при перекрытии окон; появление по наведению на нижний край экрана.
- **Единый стек-виджет (`AI Usage` ↔ «Система»):** одна капсула справа с двумя точками-индикаторами. Колёсико мыши или клик по точке переключает страницу, клик по капсуле раскрывает активный лист.
- **Виджет «Система»:** ЦП (общий процент, ядра, **топ-5 процессов по ЦП** по клику на карточку «Процессор»), ОЗУ (объём, **топ-5 процессов по памяти**), диск системного раздела, скорость сети (Rx/Tx), время работы.
- **Миксер громкости по приложениям:** управление общей громкостью, громкостью и mute каждого приложения через Core Audio (`IAudioSessionManager2`) с группировкой по исполняемому файлу и отдельной строкой системных звуков.
- **AI Usage:** компактная индикация квот Codex и Antigravity.
- **Отдельное меню настроек:** язык, палитры, тема, размер, режим показа, виджет по умолчанию, перехват `Win`, замена панели задач, автозапуск (**выключен по умолчанию**), сохранение в `%APPDATA%\dockdock\config.json`.

## Горячие клавиши и CLI-флаги

| Команда | Действие |
| --- | --- |
| `Ctrl + Alt + Shift + Q` | Аварийный выход: снять перехват `Win` и вернуть системную панель задач Windows |
| `Win` | Открыть / закрыть меню «Пуск» dockdock (когда перехват включён) |
| Колёсико на правом виджете | Переключить `AI Usage` ↔ «Система» |
| `dockdock.exe --no-replace` | Запустить без скрытия панели задач Windows и без перехвата `Win` |
| `dockdock.exe --restore-taskbar` | Немедленно восстановить панель задач Windows и выйти |

## Установка

Скачай нужный файл со страницы [Releases](../../releases):

- **`dockdock-0.8.0-setup.exe`** — установщик Inno Setup 6 на текущего пользователя (без прав администратора; английский и русский мастер; ярлык на рабочий стол и автозапуск выключены по умолчанию; при удалении автоматически запускается `--restore-taskbar`).
- **`dockdock-0.8.0-win64-portable.zip`** — портативный архив (`dockdock.exe`, `README.md`, `README.ru.md`, `LICENSE`).

## Сборка из исходников

Требования: Windows 11, Rust (MSVC toolchain), WebView2 Runtime.

```powershell
cargo build --release --locked
```

Готовый исполняемый файл появится в `target\release\dockdock.exe`.

Для запуска проверок и модульных тестов:

```powershell
cargo check --locked
cargo test --locked
```

## Создание установщика и portable-архива

```powershell
.\installer\build-installer.ps1
```

Скрипт:
1. Выполняет `cargo build --release --offline`.
2. Собирает portable-архив `dist\dockdock-0.8.0-win64-portable.zip` (`dockdock.exe`, `README.md`, `README.ru.md`, `LICENSE`).
3. При наличии установленного **Inno Setup 6 (`ISCC.exe`)** дополнительно собирает установщик `installer\output\dockdock-0.8.0-setup.exe`.

## Структура проекта

```text
dockdock/
├── src/                    # Бэкенд Rust / Win32 API / Tauri IPC
│   ├── main.rs             # Точка входа, команды IPC, трей, цикл hit-test
│   ├── config.rs           # DockConfig, Language (EN/RU), палитры, атомарное сохранение
│   ├── taskbar.rs          # Скрытие/возврат панели Windows и Ctrl+Alt+Shift+Q
│   ├── win_key.rs          # Низкоуровневый перехват одиночного Win (WH_KEYBOARD_LL)
│   ├── visibility.rs       # Умное скрытие дока (fullscreen / overlap / autohide)
│   ├── windows_list.rs     # Открытые окна и tray-only процессы
│   ├── apps.rs             # Поиск, запуск, удаление приложений и ярлыки рабочего стола
│   ├── icons.rs            # Извлечение и кэш иконок, RAII-обёртка COM
│   ├── system.rs           # CPU/RAM/Disk/Net, топ процессов, Core Audio миксер
│   └── usage.rs            # Опрос AI Usage (Codex / Antigravity)
├── ui/                     # Интерфейс WebView2 (HTML / CSS / JS)
├── docs/screenshots/       # Скриншоты интерфейса для README
├── capabilities/           # Права Tauri
├── icons/                  # Иконки приложения
├── installer/              # Inno Setup 6 сценарий и скрипт сборки дистрибутива
├── .github/workflows/      # CI-сборка релизов для GitHub Actions
├── Cargo.toml
├── tauri.conf.json
├── LICENSE
├── README.md
└── README.ru.md
```

## Лицензия

Распространяется по лицензии [MIT](LICENSE).
