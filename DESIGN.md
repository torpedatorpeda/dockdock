# DESIGN.md · dockdock (направление P1: Google Pixel / Material 3 Expressive)

> **Статус:** **dockdock v0.8.0** (направление **P1: Google Pixel / Material 3 Expressive**). Внедрено в `ui/index.html` и `ui/styles.css` (единый владелец runtime-токенов); полная двуязычная локализация **`EN / RU`** (переключатель `data-lang="ru|en"` в `#settings-panel`, разметка `data-i18n`, `data-i18n-aria`, `data-i18n-title`, `data-i18n-placeholder`); единый стек-виджет `#widget-slot` (`328px` / `344px` 1:1 с листами), миксер громкости по приложениям и окно настроек `#settings-panel`.

---

## 1. Концепция

- **Продукт и аудитория:** лёгкая настольная панель задач для Windows 11 (`dockdock`, Tauri 2 + Rust + WebView2), пользователь — владелец рабочей станции с мониторами `2560×1440` (основной) и `1920×1080` (дополнительный).
- **Главная задача и частота:** десятки раз в час переключать закреплённые и открытые окна, запускать программы через «Пуск», управлять фоновыми окнами (`^`), раскладкой, сетью, звуком, смотреть дату и проверять остаток квот **AI Usage** (`Codex` + `Antigravity`).
- **Визуальная основа (одна):** **Google Pixel / Material 3 Expressive**. Причина выбора: осознанный отход от копирования `Glass Dock` и глянцевого Apple Liquid Glass в пользу тёплых матовых тональных поверхностей, дружелюбной геометрии сквиркл↔круг и предсказуемой читаемости поверх любых обоев Windows.
- **Почему матовые поверхности, а не «стекло»:** прозрачное окно WebView2 на Windows не размывает рабочий стол позади себя (`backdrop-filter` видит только DOM внутри окна). Непрозрачные матовые слои `surface-container*` устраняют визуальный шум и гарантируют детерминированный контраст WCAG на светлых и тёмных окнах.
- **Фирменный характер и акценты:**
  - Док-пилюля в `--surface-container` с тонкой `1px` границей `--outline` и мягкой тенью Material 3 (без белых стеклянных бликов и свечений).
  - **Увеличенная кнопка «Пуск»** в залитом сквиркле `--primary` (морфинг `squircle → circle` при наведении/открытии).
  - **Активное окно** в мягком сквиркле `--primary-container` + короткая пилюля-индикатор `--primary` внутри нижней границы кнопки.
  - **Капсула AI Usage** с толстыми M3-шкалами (`7–8px`), физическим зазором `3px` между заполненной и пустой частями трека и `stop`-точкой на правом краю остатка.
- **Главный маршрут и возврат:** клик по «Пуск» / `^` / Wi-Fi+громкость / часам / капсуле AI Usage открывает ровно одну всплывающую панель над точкой вызова; повторный клик, клик вне панели или `Esc` возвращает к чистому доку. ПКМ-меню закрывается кликом вне него или `Esc`, не сбрасывая родительский «Пуск» / `^`, пока пользователь выбирает пункт.

---

## 2. Тема и цветовые роли (Material You)

### Источник и способ применения
- **Владелец во время выполнения (после согласования):** `ui/styles.css` (`:root` + модификаторы на `<body>`).
- **Переключатели на `<body>`:**
  - Палитра (`palette` из конфига): `pal-blue` (по умолчанию, «Сапфир»), `pal-sage` («Шалфей»), `pal-clay` («Терракота»), `pal-iris` («Лаванда»).
  - Тема (`theme` из конфига): по умолчанию тёмная (также допустим явный алиас `theme-dark`), светлая — `theme-light`. Устанавливать `color-scheme: dark` (тёмная) / `color-scheme: light` (светлая) на `:root`/`html`, чтобы нативные элементы и скроллбар «Пуск» соответствовали теме.
  - Плотность (`size_mode` из конфига): по умолчанию `compact` («Компакт»), крупный пресет — `size-glass` («Крупный»; внутреннее значение `glass` сохраняется для совместимости с конфигом).
- **Убираем из CSS:** жёстко заданные градиенты `#dockFill` / `#dockRim`, `.liquid-glass`, неоновые классы `emerald`/`sky`/`violet`/`amber`/`rose`, радужные градиенты `.dock-icon-fallback` / `.app-tile-fallback` и тёмно-синие `rgba` тени.

### Семантические роли (CSS-переменные)

| Группа | Переменная | Назначение |
| --- | --- | --- |
| Поверхности | `--surface` | Базовый уровень темы (резерв, `<meta>` / подложки) |
| | `--surface-container` | Док, капсула AI Usage (свёрнутая и раскрытая), «Пуск», «Фоновые программы», центр управления, календарь |
| | `--surface-container-high` | Карточки внутри AI Usage, кнопки трея, полоса настроек в «Пуск», **ПКМ-меню** и hover плиток/строк |
| | `--surface-container-highest` | Поле поиска, трек шкал (остаток), активные сегменты, тост, hover-состояние пунктов меню |
| Текст и иконки | `--on-surface` | Основной текст, часы, заголовки панелей, **текст на `--secondary-container`** |
| | `--on-surface-var` | Вторичные подписи, даты, дни недели, плейсхолдер поиска, подписи шкал |
| Акценты | `--primary` / `--on-primary` | Кнопка «Пуск», индикатор активного окна, «сегодня» в календаре, заливка/stop-точка шкал Codex, активный ползунок, `:focus-visible` |
| | `--primary-container` / `--on-primary-container` | Фон активного окна в доке, бейдж `PLUS`, активная плитка сети, открытые чипы трея |
| | `--secondary-container` / `--on-secondary-container` | Нейтрально-тональные чипы/кнопки (`--on-secondary-container` = `--on-surface`, чтобы не ронять контраст) |
| | `--tertiary` / `--on-tertiary` | Серия **Antigravity Gemini** (точка, заливка, stop-точка шкал) |
| | `--tertiary-container` / `--on-tertiary-container` | Бейдж `GEMINI`, мягкий тональный акцент второго провайдера |
| Серии данных | `--series-cdx` | `var(--primary)` — Codex |
| | `--series-agy` | `var(--tertiary)` — Antigravity Gemini |
| | `--series-3p` | Тональный приглушённый оттенок для `Claude / GPT` (см. таблицы ниже) |
| | `--bar-track` | Задний сегмент трека M3-шкалы и ползунка громкости |
| Границы и фокус | `--outline` | Тонкая `1px` граница капсул, разделителей `.dock-divider`, `.dock-pinned-sep`, `.ctx-sep` |
| | `--focus-ring` | `var(--primary)` — контур `:focus-visible` (`2px solid`, `outline-offset: 2px`) |
| Статусы | `--error` / `--on-error` | Критический остаток квоты (`<= 15%`), текст ошибки |
| | `--error-container` / `--on-error-container` | Офлайн-плитка сети, hover опасных пунктов (`Закрыть`, `Удалить…`, `Выход`), баннер ошибки |
| | `--warning` / `--warning-container` / `--on-warning-container` | Предупреждение квоты (`16–30%`) |
| | `--success` | Подтверждённое состояние «подключено» / позитивный статус при необходимости |

### Палитры: тёмная тема (по умолчанию)

| Токен | `pal-blue` (Сапфир) | `pal-sage` (Шалфей) | `pal-clay` (Терракота) | `pal-iris` (Лаванда) |
| --- | --- | --- | --- | --- |
| `--surface` | `#121318` | `#101412` | `#171210` | `#141218` |
| `--surface-container` | `#1f222a` | `#1c221e` | `#241d1b` | `#201d27` |
| `--surface-container-high` | `#282c36` | `#252d28` | `#2f2623` | `#2a2634` |
| `--surface-container-highest` | `#333845` | `#303933` | `#3b302c` | `#353042` |
| `--on-surface` | `#e4e6ed` | `#e0e6e1` | `#f0e0da` | `#e8e0f2` |
| `--on-surface-var` | `#a6adbf` | `#9ea9a0` | `#baa49c` | `#aba0bd` |
| `--primary` | `#adc6ff` | `#9ad4b0` | `#ffb59b` | `#cfbcff` |
| `--on-primary` | `#0f2f60` | `#0c3822` | `#55210b` | `#361e70` |
| `--primary-container` | `#2b4578` | `#244f38` | `#6e351e` | `#4b3685` |
| `--on-primary-container` | `#d8e2ff` | `#c7f0d6` | `#ffdbcf` | `#e8ddff` |
| `--secondary-container` | `#39455d` | `#334338` | `#4f3a31` | `#3e374e` |
| `--tertiary` | `#e0b8f0` | `#d4e89b` | `#f3c87b` | `#f0b0cb` |
| `--on-tertiary` | `#3c1c4c` | `#263307` | `#452c00` | `#4a1731` |
| `--tertiary-container` | `#4c3159` | `#3e4c1d` | `#523a12` | `#5b2d44` |
| `--on-tertiary-container` | `#f4dbff` | `#eef7c9` | `#ffe2b0` | `#ffd9e8` |
| `--series-3p` | `#9eb0d6` | `#9cb8a6` | `#c9a89c` | `#b8a9d6` |
| `--bar-track` | `#3e4454` | `#3b473f` | `#4c3d38` | `#433c54` |
| `--outline` | `rgba(166,173,191,0.22)` | `rgba(158,169,160,0.22)` | `rgba(186,164,156,0.22)` | `rgba(171,160,189,0.22)` |
| `--error` / `--error-container` / `--on-error-container` | `#ffb4ab` / `#93000a` / `#ffdad6` | то же | то же | то же |
| `--warning` / `--warning-container` / `--on-warning-container` | `#f3c87b` / `#4d3b18` / `#ffe0a3` | то же | `#f3c87b` / `#523a12` / `#ffe2b0` | `#f3c87b` / `#4d3b18` / `#ffe0a3` |
| `--success` | `#9ad4b0` | `#9ad4b0` | `#9ad4b0` | `#9ad4b0` |

### Палитры: светлая тема (`body.theme-light`)

| Токен | `pal-blue` (Сапфир) | `pal-sage` (Шалфей) | `pal-clay` (Терракота) | `pal-iris` (Лаванда) |
| --- | --- | --- | --- | --- |
| `--surface` | `#f8f9fc` | `#f4f8f5` | `#fcf6f4` | `#f8f5fc` |
| `--surface-container` | `#eef1f7` | `#e8f0ea` | `#f5ece8` | `#efeaf6` |
| `--surface-container-high` | `#e4e8f0` | `#dce7de` | `#ecdfd9` | `#e4ddef` |
| `--surface-container-highest` | `#d7dceb` | `#cfddd2` | `#e1d0c9` | `#d8cfe6` |
| `--on-surface` | `#1a1c22` | `#181e1a` | `#221a17` | `#1d1924` |
| `--on-surface-var` | `#525866` | `#4e5851` | `#5c504b` | `#554d63` |
| `--primary` | `#2d5bb9` | `#206b44` | `#a3431e` | `#5e40a6` |
| `--on-primary` | `#ffffff` | `#ffffff` | `#ffffff` | `#ffffff` |
| `--primary-container` | `#d8e2ff` | `#b9ebd0` | `#ffdbcf` | `#e8ddff` |
| `--on-primary-container` | `#0f2f60` | `#07301b` | `#451605` | `#261059` |
| `--secondary-container` | `#dfe5f2` | `#d3e2d7` | `#ebd8d0` | `#e0d7ee` |
| `--tertiary` | `#7c4ca8` | `#566b1e` | `#7e5406` | `#9c3664` |
| `--on-tertiary` | `#ffffff` | `#ffffff` | `#ffffff` | `#ffffff` |
| `--tertiary-container` | `#f0dbff` | `#e3f0bd` | `#ffdfb0` | `#ffd9e8` |
| `--on-tertiary-container` | `#3b155e` | `#273505` | `#3d2600` | `#4b0e2c` |
| `--series-3p` | `#4b5b7a` | `#456151` | `#72544a` | `#5c4e75` |
| `--bar-track` | `#cbd3e4` | `#c1d1c4` | `#d6c2b9` | `#cbc0dd` |
| `--outline` | `rgba(82,88,102,0.16)` | `rgba(78,88,81,0.16)` | `rgba(92,80,75,0.16)` | `rgba(85,77,99,0.16)` |
| `--error` / `--error-container` / `--on-error-container` | `#ba1a1a` / `#ffdad6` / `#410002` | то же | то же | то же |
| `--warning` / `--warning-container` / `--on-warning-container` | `#7f5500` / `#fde6b4` / `#3f2800` | то же | `#7e5406` / `#ffdfb0` / `#3d2600` | `#7f5500` / `#fde6b4` / `#3f2800` |
| `--success` | `#1d6b42` | `#1d6b42` | `#1d6b42` | `#1d6b42` |

### Проверенный контраст (WCAG 2.1, расчёт выполнен по hex-значениям)

| Пара | Тёмные темы (`blue` / `sage` / `clay` / `iris`) | Светлые темы (`blue` / `sage` / `clay` / `iris`) | Порог |
| --- | --- | --- | --- |
| `--on-surface` / `--surface-container` | `12.75 / 12.78 / 12.93 / 12.93` | `15.05 / 14.59 / 14.69 / 14.60` | `>= 4.5` ✓ |
| `--on-surface-var` / `--surface-container` | `7.08 / 6.66 / 7.01 / 6.71` | `6.30 / 6.37 / 6.67 / 6.76` | `>= 4.5` ✓ |
| `--on-surface-var` / `--surface-container-high` | `6.22 / 5.82 / 6.24 / 5.96` | `5.80 / 5.82 / 5.96 / 6.05` | `>= 4.5` ✓ |
| `--on-surface-var` / `--surface-container-highest` | `5.22 / 4.91 / 5.40 / 5.14` | `5.20 / 5.26 / 5.20 / 5.32` | `>= 4.5` ✓ |
| `--on-surface` / `--secondary-container` | `7.71 / 8.28 / 8.26 / 8.80` | `13.48 / 12.61 / 12.43 / 12.43` | `>= 4.5` ✓ |
| `--on-primary` / `--primary` | `7.71 / 7.74 / 7.67 / 7.80` | `6.35 / 6.47 / 6.22 / 7.61` | `>= 4.5` ✓ |
| `--on-primary-container` / `--primary-container` | `7.30 / 7.49 / 7.43 / 7.49` | `10.18 / 10.95 / 11.89 / 12.47` | `>= 4.5` ✓ |
| `--on-tertiary` / `--tertiary` | `8.40 / 10.14 / 8.28 / 8.08` | `6.08 / 5.97 / 6.65 / 6.72` | `>= 4.5` ✓ |
| `--on-tertiary-container` / `--tertiary-container` | `8.69 / 8.32 / 8.49 / 8.58` | `11.19 / 10.93 / 11.14 / 11.69` | `>= 4.5` ✓ |
| `--primary` / `--surface-container-high` | `8.18 / 8.36 / 8.67 / 8.62` | `5.17 / 5.09 / 4.77 / 5.76` | `>= 4.5` ✓ |
| `--tertiary` / `--surface-container-high` | `8.17 / 10.65 / 9.39 / 8.26` | `4.95 / 4.70 / 5.11 / 5.08` | `>= 4.5` ✓ |
| `--series-3p` / `--surface-container-high` | `6.41 / 6.61 / 6.72 / 6.79` | `5.56 / 5.36 / 5.23 / 5.67` | `>= 4.5` ✓ |
| `--error` / `--surface-container-high` | `8.23 / 8.33 / 8.70 / 8.68` | `5.26 / 5.08 / 4.96 / 4.89` | `>= 4.5` ✓ |
| `--on-error-container` / `--error-container` | `7.24` (все) | `13.26` (все) | `>= 4.5` ✓ |
| `--warning` / `--surface-container-high` | `8.88 / 9.00 / 9.39 / 9.37` | `5.34 / 5.16 / 5.11 / 4.96` | `>= 4.5` ✓ |
| `--on-warning-container` / `--warning-container` | `8.41 / 8.41 / 8.49 / 8.41` | `11.32 / 11.32 / 11.14 / 11.32` | `>= 4.5` ✓ |
| `--focus-ring` / `--surface-container-highest` | `6.86 / 7.06 / 7.50 / 7.44` | `4.63 / 4.60 / 4.16 / 5.07` | `>= 3.0` ✓ |
| `--primary` / `--bar-track` (non-text) | `5.69 / 5.75 / 6.07 / 6.11` | `4.22 / 4.06 / 3.63 / 4.39` | `>= 3.0` ✓ |
| `--tertiary` / `--bar-track` (non-text) | `5.69 / 7.33 / 6.57 / 5.85` | `4.04 / 3.75 / 3.89 / 3.88` | `>= 3.0` ✓ |

> **Запрет:** не ставить `--on-surface-var` на `--secondary-container` в тёмных темах (контраст `4.28–4.48`, ниже AA). Для текста на `--secondary-container` всегда использовать `--on-surface` / `--on-secondary-container`.

> **Не измерено:** контраст системных растровых иконок приложений (`.dock-icon img`, `.app-tile-icon img`, `.tray-row-icon img`) на фоне `--surface-container` / `--primary-container` — проверить визуально в светлой и тёмной темах на шаге QA.

---

## 3. Типографика

- **Семейство (единое, нативное для Windows 11, без сетевых шрифтов):**
  `"Segoe UI Variable", "Segoe UI", system-ui, -apple-system, sans-serif`
  Чистая кириллица, чёткий рендеринг при `100%`–`150%` DPI WebView2.
- **Числа:** `font-variant-numeric: tabular-nums` на всех процентах квот, таймерах сброса, часах, датах календаря, счётчиках окон и `CPU`/`RAM`/`Работает`.
- **Шкала ролей (Material 3 для компактной панели задач):**

| Роль | Размер / интерлиньяж | Вес | Применение |
| --- | --- | --- | --- |
| `title-medium` | `15px / 1.25` | `650` | Заголовок `AI Usage`, месяц/год в календаре (`text-wrap: balance`) |
| `title-small` | `13.5px / 1.2` (`14.5px` в `glass`) | `650` | Время в трее (`#tray-time`), названия карточек `Codex`/`Antigravity`, заголовок `Фоновые программы` |
| `body-medium` | `13px / 1.35` (`14px` в `glass`) | `400–500` | Пункты ПКМ-меню, строки «Фоновых программ»; поиск в «Пуск» — `14px` (`15px` в `glass`) |
| `body-small` | `12px / 1.3` | `500–600` | Чипы трея (`РУ`), подписи строк AI Usage, проценты `.m3-bar-top strong`, `CPU`/`RAM`, подписи плиток «Пуск» `12.5px` (`13px` в `glass`, до 2 строк) |
| `label-medium` | `11px / 1.2` (`12px` в `glass`) | `500–600` | Дата под часами, дни недели календаря, заголовки секций (`Закреплённые`, `Все приложения` — `12.5px`), метка времени обновления |
| `label-small` | `10px / 1.1` | `700` | Только короткие технические бейджи тарифа/семейства (`PLUS`, `GEMINI`) и фоллбек-монограммы |

- **Правила текста:**
  - Без `ALL-CAPS` заголовков и надписей-eyebrow (`Остальные`, `Фоновые программы`, `Сеть`, `Громкость`, `Тёмная`, `Светлая`, `Компакт`, `Крупный` — обычный регистр предложения).
  - Многоточие — только символом `…` (`Удалить…`, `Обновление…`, `Проверка…`), не `...`.
  - Бренды и коды (`CDX`, `AGY`, `Codex`, `Antigravity`, `Wi-Fi`, `Ethernet`, `CPU`, `RAM`) — оборачивать в `translate="no"`.
  - Длинные названия окон/приложений: `min-width: 0`, `overflow: hidden`, `text-overflow: ellipsis`, `white-space: nowrap` (полное название — в `title`). Длинные числа квот не сжимаются (`flex-shrink: 0`).

---

## 4. Компоновка, сетка и размеры `compact` / `glass`

- **Базовая шкала отступов (шаг `4px`, без произвольных величин):**
  `--sp-1: 4px` (внутри группы иконок/баров), `--sp-2: 8px` (между чипами/карточками), `--sp-3: 12px` (внутренний padding компактных панелей), `--sp-4: 16px` (padding «Пуск» и календаря), `--sp-5: 20px` (padding «Пуск» в `glass`).
- **Адаптивность под мониторы (`2560×1440` primary / `1920×1080` secondary):**
  - Нижний ряд `#bottom-row`: центрируется с `gap: 10px`, `bottom: 10px`, горизонтальные поля `padding: 0 24px` (`Dock + AI Usage + Система` спокойно помещаются на `1920px` и `2560px`; при раскрытии активный слот поднимается на `z-index: 25`, `#usage-sheet` растёт вверх-вправо, `#sys-sheet` — вверх-влево).
  - При ширине `< 792px` (`compact`) / `< 952px` (`glass`) `#start-panel` прижимается к краям с полем `16px`; при `< 620px` сетка «Пуск» перестраивается на `4` колонки.
  - Максимальная высота `#start-panel`: `calc(100% - 116px)` (`compact` и `glass`), чтобы полностью помещаться на `1080p`.
- **Точные метрики пресетов `compact` и `glass`:**

| Параметр | `compact` (по умолчанию) | `size-glass` («Крупный») |
| --- | --- | --- |
| `--popup-bottom` (зазор над доком) | `78px` | `96px` |
| Высота капсулы дока (`#dock-content`) | `58px` | `72px` |
| Высота контейнера `#dock-shell` (с запасом под волну/ховер) | `82px` (согласовать с Аниматором) | `98px` |
| Padding дока (`horizontal`) | `10px` | `14px` |
| Зазор между иконками дока | `4px` | `6px` |
| **Кнопка «Пуск» (увеличенный сквиркл)** | **`44×44px`**, `r: 14px → 999px`, SVG `22×22px` | **`54×54px`**, `r: 18px → 999px`, SVG `26×26px` |
| Кнопка приложения (`.dock-icon`) | `40×40px`, `r: 999px` (`.active`: `13px`) | `50×50px`, `r: 999px` (`.active`: `16px`) |
| Иконка внутри `.dock-icon` | `28×28px`, `r: 7px` | `36×36px`, `r: 9px` |
| Индикатор запущенного / активного окна | точка `4×4px` / пилюля `12×3px` (`bottom: 2px`) | точка `5×5px` / пилюля `14×3.5px` (`bottom: 3px`) |
| Разделитель закреплённые/открытые (`.dock-pinned-sep`) | `1×24px`, `margin: 0 6px` | `1×32px`, `margin: 0 8px` |
| Разделитель приложения/трей (`.dock-divider`) | `1×26px`, `margin: 0 6px` | `1×34px`, `margin: 0 8px` |
| Чипы трея (`^ · РУ`, Wi-Fi/звук) | высота `36px`, `r: 999px` | высота `44px`, `r: 999px` |
| Единый виджет `#widget-slot` (`AI Usage` / `Система`) | `306×58px` (`r: 26px`) / листы `328px` (`r: 28px`, от `right: 0`) | `332×72px` (`r: 32px`) / листы `344px` (`r: 28px`, от `right: 0`) |
| Центр управления (`#control-panel`) | ширина `324px` (миксер до `236px` со скроллом) | ширина `344px` |
| Настройки (`#settings-panel`) | ширина `520px`, `max-height: 620px` | ширина `560px`, `max-height: 620px` |
| Высота трека M3-шкалы (свёрнутая / раскрытая) | `7px` / `8px` | `8px` / `8px` |
| Меню «Пуск» (`#start-panel`) | ширина `760px`, `r: 28px`, `padding: 20px`, **`8` кол.** (`~83px`/плитка) | ширина `920px`, `r: 32px`, `padding: 24px`, **`8` кол.** (`~101px`/плитка) |
| Поиск в «Пуск» (`.start-search-wrap`) | высота `48px`, `14px`, подсказка `Enter` | высота `52px`, `15px`, подсказка `Enter` |
| Высота области сетки `.start-scroll` | `max-height: 490px` (`flex: 1 1 auto`, ~`40` плиток сразу) | `max-height: 590px` |
| Плитка «Пуск» (`.app-tile`) | сквиркл `52×52px` (`r: 15px`), иконка `40×40px`, текст `11.5px` (до 2 строк) | сквиркл `60×60px` (`r: 17px`), иконка `46×46px`, текст `12px` (до 2 строк) |
| Круглые кнопки футера «Пуск» | `32×32px` | `36×36px` |

---

## 5. Поверхности, радиусы, тени и компоненты

### Токены формы и теней (матовая иерархия M3)
- **Радиусы:** `--r-pill: 999px`, `--r-panel: 28px` (`32px` в `glass`), `--r-popup: 24px`, `--r-menu: 20px`, `--r-card: 20px`, `--r-tile: 16px`, `--r-item: 12px`, `--r-squircle-sm: 13px`, `--r-squircle-md: 14px` (`18px` в `glass`).
- **Границы:** `1px solid var(--outline)` только на **внешних** плавающих поверхностях (док, AI Usage, всплывающие панели, меню) и разделителях. Вложенные карточки (`.usage-card`, `.ctrl-net-tile`, `.start-appearance-row`) разделяются **тоном поверхности**, без лишнего «бордера в бордере».
- **Тени (нейтральные, без цветного свечения и белых inset-бликов):**
  - `--shadow-dock`: `0 12px 28px rgba(0, 0, 0, 0.28)` (светлая: `0 10px 26px rgba(15, 23, 42, 0.14)`)
  - `--shadow-popup`: `0 16px 36px rgba(0, 0, 0, 0.34)` (светлая: `0 14px 32px rgba(15, 23, 42, 0.16)`)
  - `--shadow-menu`: `0 10px 26px rgba(0, 0, 0, 0.36)` (светлая: `0 10px 24px rgba(15, 23, 42, 0.18)`)
  - `--shadow-start`: `0 4px 12px rgba(0, 0, 0, 0.20)` (светлая: `0 3px 10px rgba(15, 23, 42, 0.18)`)

### Док и трей (`#dock-shell`, `#dock-content`, `#dock-tray`)
- **Капсула:** сплошной матовый `--surface-container`, `1px solid var(--outline)`, `--shadow-dock`. При сохранении SVG-контура `#dock-svg` заливка `#dockFill` и обводка `#dockRim` должны ссылаться на `var(--surface-container)` и `var(--outline)` (`stroke-width: 1`), без линейного синего градиента.
- **Кнопка «Пуск» (`#dock-start`):** увеличенный сквиркл `var(--primary)`, иконка `var(--on-primary)` (4 скруглённых квадрата `rx="2.4"`, единый `currentColor`, без голубого цвета). Наведение/открытое меню: морфинг в круг (`border-radius: 999px`); нажатие: масштаб `0.95`.
- **Иконки приложений (`.dock-icon`):**
  - Покой: прозрачный круг, без рамки.
  - Наведение: фон `--surface-container-highest`.
  - Запущено (`.running`): точка `--on-surface-var` внутри нижней кромки (`bottom: 2px`), **не** за пределами кнопки (`bottom: -6px` убираем).
  - Активное окно (`.active`): фон `--primary-container`, сквиркл `13px`/`16px`, нижняя пилюля `--primary` (`12×3px` / `14×3.5px`).
  - Фоллбек-иконки (`.dock-icon-fallback`): спокойный тональный квадрат `--secondary-container` / `--on-surface` (либо `--primary-container` / `--on-primary-container`) вместо радужных градиентов.
  - Разделитель `.dock-pinned-sep`: тонкая вертикальная черта `var(--outline)` строго по центру высоты капсулы (`align-self: center`), видна только когда есть и закреплённые, и незакреплённые окна.
- **Трей (`#dock-tray`):**
  - Группа `^ · РУ`: объединённая тональная пилюля `.tray-pill-group` (`--surface-container-high`, `999px`), внутри остаются отдельные `<button>` `#dock-tray-btn` и `#dock-lang-btn` (с локальным hover `--surface-container-highest` и тонким `1px` разделителем или точкой `·`).
  - Кнопка `#dock-ctrl-btn` (Wi-Fi / Ethernet / звук): пилюля `--surface-container-high`; при открытом центре управления — `--primary-container` / `--on-primary-container`.
  - Кнопка `#dock-clock-btn`: время (`--on-surface`, `tabular-nums`) + короткая дата (`--on-surface-var`), прозрачный покой, hover `--surface-container-high`, открытый календарь `--primary-container`.

### Меню «Пуск» (`#start-panel`, v0.5.0)
- Матовая поверхность `--surface-container`, `1px solid var(--outline)`, `--shadow-popup`.
- **Поиск (`.start-search-wrap`):** пилюля `--surface-container-highest`, высота `48px` (`52px` в `glass`), `999px`, без рамки; при `:focus-within` — чёткий контур `2px solid var(--focus-ring)`. Справа при непустом запросе показывается подсказка `<kbd id="search-enter-hint" class="search-hint">Enter</kbd>` и кнопка очистки `#search-clear` (`26×26px`).
- **Зона перетаскивания «В избранное» (`#start-drop-zone`):** скрыта в покое, появляется сразу под поиском (над `#start-scroll` и блоком «Закреплённые») при `body.is-dragging-app`. Высота `44px`, `r: 16px`, `--surface-container-high`, пунктир `1.5px dashed var(--outline)`. При наведении (`.is-over`): `--primary-container` / `--on-primary-container`, `2px dashed var(--primary)`, `scale(1.015)`. Текст обновляется через `#start-drop-zone-lbl`.
- **Призрак перетаскивания (`#drag-ghost`, v0.6.0):** компактный Pixel-сквиркл `64×64px` (`margin: -32px 0 0 -32px`, `r: 18px`, `border: 2px solid var(--outline)`, `--shadow-menu`) только с `#drag-ghost-icon` (`46×46px` с тряской `m3DragJiggle`). JS пишет раздельные `style.translate` и `style.rotate` (без `transform: translate3d(...)`), чтобы `scale: 1.06` в `.is-fav` масштабировал строго вокруг центра без смещения от курсора. Во время перетаскивания (`body.is-dragging-app`) выделение текста заблокировано.
- **Быстрая непрерывная сетка (8 колонок, без алфавитных разделителей):**
  - **`.start-pinned-block`** — выделенный тональный блок (`--surface-container-high`, `r: 20px`/`24px`, `padding: 10px 12px` / `12px 14px`) с заголовком `Закреплённые` и счётчиком `#start-pinned-count`; при перетаскивании над ним получает `.is-drop-target` (`box-shadow: 0 0 0 2px var(--primary)`). Автоматически скрывается, если `#start-grid-top.hidden`.
  - **`#start-grid-rest`** — одна непрерывная плотная сетка `8` колонок (`gap: 4px 6px` в `compact`, `6px 8px` в `glass`, `5` колонок на `< 620px`).
  - **`.app-tile-icon`** — сквиркл `52×52px` (`60×60px` в `glass`), `--surface-container-high` (внутри `.start-pinned-block` — `--surface-container`), `1px solid var(--outline)`, иконка `40×40px` (`46×46px` в `glass`). На hover: подъём и масштаб `translate3d(0, -3px, 0) scale(1.10)`, при нажатии `scale(0.90)`.
  - **`.app-tile-name`** — `--on-surface`, `11.5px` (`12px` в `glass`), до 2 строк (`-webkit-line-clamp: 2`, `line-height: 1.2`).
- **Лаконичный футер (`#start-panel`, v0.7.0):** полоса `.start-appearance-row` вынесена в выделенное окно `#settings-panel`. В «Пуск» осталась одна чистая строка: `Телефон`, `Выход` | `CPU`/`RAM`/`Работает` (`tabular-nums`) | круглые кнопки `Wi-Fi`, `Настройки dockdock` (`#btn-start-settings` открывает `#settings-panel`), `Питание`.

### «Фоновые программы» (`#tray-panel`) и выбор окна (`#win-picker-panel`)
- **Критическое требование:** у `#tray-list` **запрещены** `max-height` и полосы прокрутки (`overflow-y: auto/scroll`). Панель свободно растёт вверх по числу окон. Внешний `overflow: hidden` — только для клипа углов `24px`.
- **Заголовок (`.tray-panel-header`):** название слева (`--on-surface`, `font-weight: 600`), справа счётчик (`.tray-count`) в компактной пилюле `--surface-container-highest` (`--on-surface`, `tabular-nums`, min-width `24px`).
- **Строки (`.tray-row`):** min-height `40px`, `r: 14px`, `padding: 0 8px`, иконка `22×22px`, название в одну строку (`truncate`), кнопка закрытия `.tray-close-btn` (`26×26px`, `999px`, в покое `opacity: 0.45`, на hover/focus-within `opacity: 1`, на hover самой кнопки — `--error-container` / `--on-error-container`). Важно: строка не прячет крестик полностью в `opacity: 0` ради доступности с клавиатуры и тачпада.
- **Пустое состояние (`.tray-empty`):** `Нет активных окон`, `--on-surface-var`.

### Контекстные ПКМ-меню (`.ctx-menu`)
- **Единый тон:** `--surface-container-high` (на 1 ступень выше панелей — читаемо поверх «Пуск» и «Фоновых программ» без блюра), `1px solid var(--outline)`, `--shadow-menu`, `r: 20px`, `padding: 6px`.
- **Размеры и состав:**
  - `#ctx-menu` (меню «Пуск» и приложений): ширина `248px`, заголовок приложения, `Открыть`, `Запуск от имени администратора`, `Расположение файла`, `Закрепить в доке`, `Закрепить вверху меню`, `Закрыть окно` (при наличии `hwnd`), разделитель, `Удалить…` (danger).
  - `#tray-ctx-menu` (компактное меню трея): ширина `212px`, заголовок окна, **ровно 3 пункта**: `Открыть`, `Расположение файла` (скрывается, если нет пути), разделитель, `Закрыть` (danger).
  - `#dock-ctx-menu` (фон дока): ширина `236px`, `dockdock v0.8.0`, `Настройки dockdock…` (`open-settings`), `Размер: Крупный` / `Размер: Компакт`, `Показ: Всегда`, разделитель, `Обновить окна`, `Пересканировать приложения`, `Обновить AI Usage`, разделитель, `Выход и панель Windows` (danger).
  - `#power-panel`: ширина `212px`, `Заблокировать`, `Сон`, `Перезагрузка`, `Выключение` (danger), разделитель, `Выход из dockdock` (danger).
- **Пункты (`.ctx-item`):** min-height `36px`, `r: 12px`, `padding: 8px 12px`, `--on-surface`; hover `--surface-container-highest`; danger hover `--error-container` / `--on-error-container`; `:focus-visible` контур `--focus-ring`. Разделитель `.ctx-sep`: `1px`, `--outline`, `margin: 4px 8px`.

### Центр управления и миксер громкости (`#control-panel`, v0.7.0)
- Ширина `324px` (`344px` в `glass`), `--surface-container`, `r: 26px`, `padding: 14px`, `--shadow-popup`.
- Сверху: плитка сети Quick Settings (`.ctrl-row`), разделитель `.ctrl-sep`, блок общей громкости (`Общая громкость`, `#ctrl-vol-slider`, `#ctrl-mute-btn`).
- Снизу: разделитель `.ctrl-sep`, заголовок `Приложения` + счётчик `#ctrl-apps-count`, скроллируемый список `#ctrl-app-sessions` (`max-height: 236px`, `overflow-y: auto`, `scrollbar-width: thin`). Каждая строка `.ctrl-app-row` содержит `.ctrl-app-ico` (`20×20`, `r: 6px`), `.ctrl-app-name`, `.ctrl-app-mute`, `.ctrl-app-pct` (`tabular`) и тонкий `6px` `.ctrl-app-slider.ctrl-slider` (`.is-muted` приглушает цвет/непрозрачность). Заглушка `#ctrl-apps-empty`.

### Окно настроек (`#settings-panel`, v0.8.0)
- По центру над доком (`width: 520px` compact / `560px` glass, `max-height: min(744px, calc(100% - 96px))`, `overflow-y: auto`, `scrollbar-gutter: stable`, `r: 28px`/`32px`, `z-index: 44`). Открывается по `#btn-start-settings` или из `#dock-ctx-menu`.
- Шапка `Настройки` + бейдж `dockdock v0.8.0` + `#settings-close`.
- 3 тональные секции (`.settings-section`, `--surface-container-high`, `r: 20px`):
  - **Внешний вид:** 4 палитры `.pal-swatch-btn[data-palette]`, тема `.seg-btn[data-theme]`, размер `.seg-btn[data-size]`, **язык** `.seg-btn[data-lang="ru|en"]` (`Русский` / `English`, `settings.language`).
  - **Поведение:** показ дока `.seg-btn[data-dock-mode]`, виджет по умолчанию `.seg-btn[data-active-widget]`, 3 M3 Expressive переключателя `.m3-switch` (`#set-replace-taskbar`, `#set-intercept-win`, `#set-autostart`).
  - **Система и безопасность:** `#set-open-win-settings`, `#set-open-config-dir`, `#set-refresh-usage`, однострочная памятка `Ctrl + Alt + Shift + Q` и danger tonal кнопка `#set-quit`.

### Календарь (`#calendar-panel`)
- Ширина `284px`, `--surface-container`, `r: 26px`, `padding: 16px`, `--shadow-popup`.
- Шапка: месяц и год (`title-medium`, `capitalize`), справа 3 круглые кнопки `30×30px` `--surface-container-high` (`‹`, `●`, `›` — с `aria-label`: `Предыдущий месяц`, `Сегодня`, `Следующий месяц`).
- Дни недели: `Пн`–`Вс`, `label-medium`, `--on-surface-var`.
- Сетка дней (`.cal-day`): ячейки `34×34px`, `r: 999px`, `tabular-nums`. Чужие месяцы — `.muted` (`opacity: 0.42`). Сегодня — `.today`: заливка `--primary`, текст `--on-primary`, `font-weight: 700` (без теневого свечения).

### Капсула AI Usage (`#usage-slot`, `#usage-morph`)
- **Единственный трансформируемый матовый контейнер** (`--surface-container`, `1px solid var(--outline)`), никаких shimmer-бликов.
- **Свёрнутый вид (`#usage-bar-toggle`):**
  - Две колонки-шкалы `.m3-bar-row` рядом (`gap: 14px`, `padding: 0 16px`):
    - **Codex:** сверху `CDX · {wk}%` (`--on-surface-var`) и **`{5h}%`** (`--on-surface`, bold, `tabular-nums`); снизу **толстая M3-шкала** `7–8px`: заливка `--series-cdx` (`--primary`), при `< 100%` — **зазор `3px`**, остаток `--bar-track`, `stop`-точка `3px` (`--series-cdx`) в `right: 2px`.
    - **Antigravity:** сверху `AGY · {wk}%` и **`{5h}%`**; снизу та же M3-шкала цветом `--series-agy` (`--tertiary`) и `stop`-точкой `--series-agy`.
  - При остатке `<= 30%` заливка/точка/процент переходят на `--warning`, при `<= 15%` — на `--error`.
  - При `100%` заливка занимает весь трек без зазора и пустого остатка (без одиночной stop-точки поверх 100%).
- **Раскрытый вид (`.usage-morph.expanded`):**
  - Та же капсула расширяется **вверх и вправо** (`284 → 328px` / `312 → 352px`), `border-radius: 28px`, `--shadow-popup`. Между верхним блоком и нижней сводной строкой — `1px solid var(--outline)`.
  - Шапка: `AI Usage` + тихий статус `live`, справа круглые `30×30px` кнопки `--surface-container-high` (`↻`, `⌄`).
  - Две внутренние карточки (`.usage-card`): фон `--surface-container-high`, `r: 20px`, `padding: 12px`, **без рамки** (тональный контраст):
    - **Codex:** точка `--series-cdx` + `Codex` + пилюля `PLUS` (`--primary-container` / `--on-primary-container`), 2 толстые M3-шкалы (`8px`, зазор `3px`, stop-точка `3.5px`): `5ч · сброс …` и `Неделя · сброс …`.
    - **Antigravity:** точка `--series-agy` + `Antigravity` + пилюля `GEMINI` (`--tertiary-container` / `--on-tertiary-container`), 2 шкалы Gemini (`--series-agy`), разделитель `1px var(--outline)`, 2 шкалы `Claude / GPT` (`--series-3p`).
  - Ошибка (`.usage-err`): плашка `--error-container` / `--on-error-container`, `r: 10px`, `padding: 6px 8px`, текст указывает причину и действие (например, «Обновите токен и нажмите ↻»).
  - Время обновления (`#usage-updated`): `Обновлено HH:MM` (или `Обновление…`), `--on-surface-var`, `tabular-nums`, выравнивание по правому краю.

### Единый стек-виджет `AI Usage` + `Система` (`#widget-slot`, v0.7.0)
- Одна матовая капсула справа от `#dock-shell` (`306×58px` compact / `332×72px` glass, без соседнего второго слота — **перекрытий нет**).
- Переключение через `data-active-widget="usage" | "sys"` на `#widget-slot` и вертикальный индикатор `.widget-dots` справа (`#widget-dot-usage`, `#widget-dot-sys`: активная — вертикальная пилюля `6×16px` `--primary`, неактивная — круг `6×6px` `--outline`). Страницы `#widget-page-usage` и `#widget-page-sys` внутри `#widget-pages` сменяются по `translateY` + `opacity`.
- Оба раскрытых листа (`#usage-sheet`, `#sys-sheet`) живут внутри `#widget-slot` и якорятся строго `right: 0; bottom: 0` (`328px` / `344px`).
- **Кликабельные карточки в `#sys-sheet`:** `#sys-card-cpu` и `#sys-card-ram` имеют `role="button"`, `tabindex="0"`, `aria-pressed`, `data-sort="cpu|ram"`, активный контур `1.5px solid var(--primary)` (`.is-selected`) и переключают заголовок `#sys-top-title` (`Топ по памяти` ↔ `Топ по ЦП`).

### Тост (`#toast`)
- Сверху по центру (`top: 16px`), `--surface-container-highest`, `--on-surface`, `1px solid var(--outline)`, `r: 999px`, `padding: 8px 16px`, `--shadow-popup`. Обязательно `role="status"` и `aria-live="polite"`.

### Матрица состояний интерактивных элементов
| Состояние | Правило P1 |
| --- | --- |
| Покой | Тональная заливка без лишних теней и рамок |
| Наведение | Сдвиг на `+1` ступень `--surface-container-*`, у «Пуск» `squircle → circle` |
| Нажатие (`:active`) | Короткий press (`scale(0.96–0.98)`) / уплотнение фона |
| Фокус (`:focus-visible`) | `outline: 2px solid var(--focus-ring); outline-offset: 2px` (запрещён голый `outline: none`) |
| Выбрано / открыто | `--primary-container` + `--on-primary-container` (для палитры — кольцо `--primary` и активная пилюля) |
| Загрузка | Текст с `…` (`Обновление…`), вращение иконки `↻` (остановка при `prefers-reduced-motion`) |
| Пусто | Осмысленный текст `--on-surface-var` (`Ничего не найдено`, `Нет активных окон`, прочерк `—%` при отсутствии данных) |
| Ошибка / опасное | `--error-container` / `--on-error-container` (и `--error` для текста/шкал `<= 15%`) |
| Недоступно | `opacity: 0.45`, `cursor: not-allowed` |

---

## 6. Движение и доступность (контракт для согласования с Аниматором)

- **Характер движения P1:** пружинная, но спокойная физика Material 3 Expressive (упругий `standard/emphasized decelerate`, **без** размытия `filter: blur()` и **без** стеклянных `shimmer`-бликов!).
- **Непрерывные и тактильные micro-interactions (v0.4, `ui/styles.css`):**
  - Neighbor Cushion: `.dock-icon` использует независимый CSS-свойство `translate: var(--cushion-x, 0px) 0`, не конфликтующий с hover/launch `transform`.
  - Launch Bounce: `.dock-icon.is-launching` (`m3LaunchBounce`) и `.app-tile.is-launching .app-tile-icon` (`m3TileBounce`).
  - Поворот 4-квадратной иконки «Пуск» (`.start-logo`): `rotate(12deg)` на hover, `rotate(90deg)` при `.is-active`, `scale(0.88)` на `:active`.
  - AI Usage: stagger шкал `bar-d1..d6` (`80..240ms`), пульсация карточки `.usage-card.is-pulsing` (`m3CardTick`), одиночное вращение `#usage-refresh.spin-once`, дыхание `.dot.tone-error` / `.mini-dot.tone-error` (`m3LowBreath`).
  - Тост `.m3-toast`: вход/выход `m3ToastIn` / `m3ToastOut` (`data-state="opening|closing"`) и нижняя полоса таймера `::after` (`--toast-dur`, `scaleX(1 → 0)`).
  - Свотчи палитры: `.pal-swatch-btn.is-popping .pal-dot` (`m3SwatchPop`).
  - Скрытие и пауза дока: `#bottom-row.dock-hidden` / `#dock-shell.dock-hidden` / `#usage-slot.dock-hidden` (GPU-слайд вниз), `body.dock-suspended *` (полная пауза анимаций во время полноэкранных игр/видео).
  - Drag-and-drop в «Пуск»: `body.is-dragging-app` блокирует `user-select`, включает плавный вход `#start-drop-zone:not(.hidden)` (`m3DropZoneIn`), `.start-drop-zone.is-over` и рамку `.start-pinned-block.is-drop-target`.
  - `@media (prefers-reduced-motion: reduce)`: отключение всех пружин, `m3LowBreath`, `m3Ripple`, `m3ToastBar`, `m3DropZoneIn`, `translate`, `is-launching` и слайдов.
- **Доступность (чек-лист):**
  - Все кнопки-иконки (включая `#dock-start`, `#btn-start-wifi`, `#btn-start-settings`, `#btn-start-power`, `#usage-refresh`, `#usage-collapse`, `#cal-prev`, `#cal-today`, `#cal-next`, `#ctrl-mute-btn`, `#search-clear`, `.tray-close-btn`, круглые свотчи палитры) имеют понятный русский `aria-label`.
  - Строки `.tray-row` в `#tray-list` и `#win-picker-list`: перевести на семантический `<button>` либо добавить `role="button"`, `tabindex="0"` и обработку `Enter`/`Space` (согласовать с Инженером).
  - `#app-search` и `#ctrl-vol-slider`: явный `aria-label`.
  - `#toast` и ошибки квот: `aria-live="polite"`.
  - SVG-иконки декоративные — `aria-hidden="true"`.
  - Цели нажатия в панели задач/панелях: `>= 32px` (основные кнопки дока `40–54px`, чипы трея `36–44px`, строки меню `>= 36px`).

---

## 7. Данные и шкалы

- **AI Usage (`Codex`, `Antigravity`):**
  - Единица: остаток квоты в `%` (`0–100`), целое округление `Math.round`.
  - Источники: `Codex` (`chatgpt.com/backend-api/wham/usage`, окна `5ч` и `неделя`), `Antigravity` (`agy.exe usage --json`, группы `Gemini Models` и `Claude and GPT models`, окна `5ч` и `неделя`).
  - Время сброса: обратный отсчёт от `reset_at_unix` (локальное время пользователя); формат `Xd Yh`, `Xh YYm`, `Xm`, при `<= 0` — `сброс сейчас`.
  - Время обновления: локальные `HH:MM` (`Intl.DateTimeFormat` или `padStart`).
  - Пропуски / отсутствие данных: показывать `—%`, заливку `0%`, **не** подменять нулём и **не** рисовать пугающий красный статус `--error`.
  - Правило шкал M3: трек делится на `fill` (`pct%`), зазор `3px`, `rem` (`flex: 1`, только если `pct < 100`) и `stop-dot` на правом краю `rem` (только при `pct < 100`). **Каждая** шкала обязательно подписана текстом (кодирование не только цветом!).
  - Пороги статуса: `> 30%` — базовый цвет серии (`--series-cdx` / `--series-agy` / `--series-3p`), `16–30%` — `--warning`, `0–15%` — `--error`.
- **Телеметрия «Пуск»:** `CPU` (`%`), `RAM` (`%`), `Работает` (`d д h ч` / `h ч m мин`), `tabular-nums`.

---

## 8. Контракт CSS-переменных и классов (для Инженера и Аниматора)

### Неприкосновенные ID (существующая привязка `ui/app.js` — НЕ менять!)
- **Каркас и док:** `#stage`, `#toast`, `#bottom-row`, `#dock-shell`, `#dock-svg`, `#dock-path`, `#dock-content`, `#dock-icons`, `#dock-start`, `#dock-apps-list`, `#dock-tray`, `#dock-tray-btn`, `#tray-chev`, `#dock-lang-btn`, `#dock-ctrl-btn`, `#tray-net-ico`, `#tray-vol-ico`, `#dock-clock-btn`, `#tray-time`, `#tray-date`.
- **«Пуск»:** `#start-panel`, `#app-search`, `#search-clear`, `#start-scroll`, `#start-grid-top`, `#start-rest-label`, `#start-grid-rest`, `#start-empty`, `#btn-phone`, `#btn-exit-start`, `#stat-cpu`, `#stat-ram`, `#stat-uptime`, `#btn-size-toggle`, `#size-toggle-lbl`, `#btn-start-wifi`, `#btn-start-settings`, `#btn-start-power`.
- **Контекстные меню и попапы:** `#ctx-menu`, `#ctx-title`, `#ctx-pin-dock`, `#ctx-pin-start`, `#ctx-close-win`, `#ctx-uninstall`, `#tray-ctx-menu`, `#tray-ctx-title`, `#tray-ctx-reveal`, `#dock-ctx-menu`, `#dock-ctx-size`, `#tray-panel`, `#tray-count`, `#tray-list`, `#control-panel`, `#ctrl-net-icon`, `#ctrl-net-title`, `#ctrl-net-sub`, `#ctrl-net-open`, `#ctrl-vol-val`, `#ctrl-mute-btn`, `#ctrl-vol-slider`, `#calendar-panel`, `#cal-month-title`, `#cal-prev`, `#cal-today`, `#cal-next`, `#cal-days`, `#power-panel`, `#win-picker-panel`, `#win-picker-title`, `#win-picker-count`, `#win-picker-list`.
- **AI Usage:** `#usage-slot`, `#usage-morph`, `#usage-bar-toggle`, `#usage-refresh`, `#usage-collapse`, `#usage-updated`, `#cdx-plan`, `#cdx-head-dot`, `#cdx-mini-dot`, `#cdx-5h-lbl`, `#cdx-5h-pct`, `#cdx-5h-bar`, `#cdx-wk-lbl`, `#cdx-wk-pct`, `#cdx-wk-bar`, `#cdx-err`, `#cdx-mini-5h`, `#cdx-mini-wk`, `#cdx-mini-b1`, `#cdx-mini-b2`, `#agy-head-dot`, `#agy-mini-dot`, `#agy-g5-lbl`, `#agy-g5-pct`, `#agy-g5-bar`, `#agy-gw-lbl`, `#agy-gw-pct`, `#agy-gw-bar`, `#agy-35-lbl`, `#agy-35-pct`, `#agy-35-bar`, `#agy-3w-lbl`, `#agy-3w-pct`, `#agy-3w-bar`, `#agy-err`, `#agy-mini-5h`, `#agy-mini-wk`, `#agy-mini-b1`, `#agy-mini-b2`.

### Новые классы и атрибуты на согласование
| Слой | Контракт | Кто подключает |
| --- | --- | --- |
| `<body>` | `.pal-blue` / `.pal-sage` / `.pal-clay` / `.pal-iris`; `.theme-light` (тёмная по умолчанию); `.size-glass` (компакт по умолчанию) | Инженер (`config.rs` + `get_bootstrap` + команды смены) |
| Полоса оформления в «Пуск» | `.start-appearance-row`, `.palette-group`, `.pal-swatch-btn[data-palette]` (`.active`), `.seg-group`, `.seg-btn[data-theme]` (`.active`), `#btn-size-toggle` сохраняется | Инженер + Дизайнер |
| Док-кнопка приложения | Добавить классы `.running` (есть окна) и `.active` (foreground) на саму `.dock-icon` (не только на `.dock-dot`!) | Инженер (`renderDock`) |
| Трей в доке | `.tray-pill-group` вокруг `#dock-tray-btn` и `#dock-lang-btn`; `.is-active` на `#dock-ctrl-btn` / `#dock-clock-btn` при открытой панели | Инженер + Дизайнер |
| M3-шкалы AI Usage | `.m3-bar-row`, `.m3-bar-top`, `.m3-track`, `.m3-fill`, `.m3-rem` (зазор `3px` + `::after` stop-dot); тоновые классы `series-cdx`, `series-agy`, `series-3p`, `tone-warning`, `tone-error`, `is-full` (скрывает `.m3-rem` при `100%`) | Инженер (`setBarPair` + `renderUsage`) |
| Слайдер громкости | CSS-переменная `--vol-pct` (например `50%`) на `#ctrl-vol-slider`, обновляется в `renderControlPanel` и `input`-слушателе | Инженер |
| Текстовые правки | `Компакт` / `Крупный` (вместо `Glass` / `Как Glass Dock`, внутренний ключ `'compact'|'glass'` остаётся прежним), `…` вместо `...`, `aria-label` на icon-кнопках | Инженер + Дизайнер |
