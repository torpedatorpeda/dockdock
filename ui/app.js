(() => {
  'use strict';

  const tauri = window.__TAURI__;
  const invoke = tauri?.core?.invoke;
  const listen = tauri?.event?.listen;

  const reducedMotion = window.matchMedia
    ? window.matchMedia('(prefers-reduced-motion: reduce)')
    : { matches: false };

  // ---------- MOTION TIMINGS (synced with --m3-dur-* tokens) ----------
  const POPUP_OPEN_MS = {
    start: 350,
    tray: 300,
    picker: 280,
    control: 280,
    calendar: 280,
    usage: 350,
    sys: 350,
    settings: 300,
    power: 200,
    ctx: 200,
    toast: 220,
  };

  const POPUP_CLOSE_MS = {
    start: 180,
    tray: 160,
    picker: 160,
    control: 160,
    calendar: 160,
    usage: 180,
    sys: 180,
    settings: 160,
    power: 120,
    ctx: 120,
    toast: 150,
  };

  const THEME_TRANSITION_MS = 340;
  const VALID_PALETTES = new Set(['blue', 'sage', 'clay', 'iris']);

  // ---------- I18N (EN / RU instant localization) ----------
  const I18N = {
    ru: {
      'common.app': 'Приложение',
      'common.window': 'Окно',
      'common.process': 'Процесс',
      'common.close': 'Закрыть',
      'common.closeItem': 'Закрыть {name}',
      'common.noData': 'Нет данных',
      'common.off': 'Выкл',
      'common.error': 'Ошибка',
      'common.ok': 'ОК',
      'common.gb': 'ГБ',
      'common.mb': 'МБ',
      'common.kbps': 'КБ/с',
      'common.mbps': 'МБ/с',

      'size.compact': 'Компакт',
      'size.glass': 'Крупный',
      'size.label': 'Размер: {label}',

      'dockMode.smart': 'Умный',
      'dockMode.fullscreen': 'Полный экран',
      'dockMode.autohide': 'Авто',
      'dockMode.always': 'Всегда',
      'dockMode.ctx': 'Показ: {label}',
      'dockMode.aria': 'Режим показа дока: {label}',
      'dockMode.toast': 'Показ дока: {label}',

      'widget.openUsage': 'Открыть сводку квот AI Usage',
      'widget.openSys': 'Открыть системный монитор',

      'drag.fav': 'В избранное',
      'drag.dropToAdd': 'Отпустите, чтобы добавить',
      'drag.addedFav': 'Добавлено в избранное: {name}',
      'drag.shortcutCreated': 'Ярлык создан на рабочем столе: {name}',

      'ctx.pinDock': 'Закрепить в доке',
      'ctx.unpinDock': 'Открепить из дока',
      'ctx.pinStart': 'Закрепить вверху меню',
      'ctx.unpinStart': 'Убрать из верха меню',
      'ctx.adminToast': 'Запуск от имени администратора: {name}',
      'ctx.dockUpdated': 'Док обновлён: {name}',
      'ctx.menuUpdated': 'Меню обновлено: {name}',
      'ctx.uninstallerStarted': 'Деинсталлятор запущен',
      'ctx.windowsRefreshed': 'Список окон обновлён',
      'ctx.appsFound': 'Приложений найдено: {count}',
      'ctx.closed': 'Закрыто: {name}',
      'ctx.closeFailed': 'Не удалось закрыть',

      'tray.empty': 'Нет активных окон',

      'sys.threads': '{count} пот.',
      'sys.processes': '{count} проц.',
      'sys.uptime': 'Работает {value}',
      'sys.diskFree': '{free} своб. из {total} ГБ',
      'sys.topCpu': 'Топ по ЦП',
      'sys.topRam': 'Топ по памяти',
      'sys.offline': 'Нет сети',
      'sys.uptimeDays': '{d} д {h} ч',
      'sys.uptimeHrs': '{h} ч {m} мин',

      'ctrl.connected': 'Подключено',
      'ctrl.notConnected': 'Не подключено',
      'ctrl.offline': 'Нет сети',
      'ctrl.checking': 'Проверка…',
      'ctrl.masterVolume': 'Общая громкость',
      'ctrl.appsTitle': 'Приложения',
      'ctrl.noAudio': 'Нет активных источников звука',
      'ctrl.muteApp': 'Выключить звук: {name}',
      'ctrl.unmuteApp': 'Включить звук: {name}',
      'ctrl.volumeApp': 'Громкость: {name}',
      'ctrl.muteFailed': 'Не удалось переключить звук',
      'ctrl.systemSounds': 'Системные звуки',

      'cal.weekdays': ['Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб', 'Вс'],

      'usage.5h': '5ч',
      'usage.5hReset': '5ч · сброс {time}',
      'usage.weekly': 'Неделя',
      'usage.weeklyReset': 'Неделя · сброс {time}',
      'usage.g5': 'Gemini 5ч',
      'usage.g5Reset': 'Gemini 5ч · {time}',
      'usage.gw': 'Gemini нед',
      'usage.gwReset': 'Gemini нед · {time}',
      'usage.t5': 'Claude / GPT · 5ч',
      'usage.t5Reset': 'Claude / GPT · 5ч · {time}',
      'usage.tw': 'Claude / GPT · неделя',
      'usage.twReset': 'Claude / GPT · нед · {time}',
      'usage.updatedAt': 'Обновлено {time}',
      'usage.updating': 'Обновление…',
      'usage.refreshed': 'Квоты AI Usage обновлены',
      'usage.refreshError': 'Ошибка обновления квот',
      'usage.resetNow': 'сброс сейчас',
      'usage.cdDays': '{d}д {h}ч',
      'usage.cdHrs': '{h}ч {m}м',
      'usage.cdMins': '{m}м',

      'toast.settingFailed': 'Не удалось изменить настройку',
      'toast.phoneNotFound': 'Приложение «Связь с телефоном» не найдено',
      'toast.initError': 'Ошибка инициализации: {err}',
      'toast.langSwitched': 'Язык: Русский',

      // --- Static HTML keys (ui/index.html data-i18n*) ---
      'cal.aria': 'Календарь',
      'cal.next': 'Следующий месяц',
      'cal.prev': 'Предыдущий месяц',
      'cal.today': 'Сегодня',
      'cal.todayAria': 'Перейти к сегодня',
      'cal.wd0': 'Пн',
      'cal.wd1': 'Вт',
      'cal.wd2': 'Ср',
      'cal.wd3': 'Чт',
      'cal.wd4': 'Пт',
      'cal.wd5': 'Сб',
      'cal.wd6': 'Вс',

      'ctrl.apps': 'Приложения',
      'ctrl.appsEmpty': 'Нет активных источников звука',
      'ctrl.aria': 'Центр управления',
      'ctrl.masterVol': 'Общая громкость',
      'ctrl.muteAria': 'Отключить или включить звук',
      'ctrl.muteTitle': 'Звук вкл/выкл',
      'ctrl.netChecking': 'Проверка…',
      'ctrl.netOpen': 'Параметры',
      'ctrl.netTitle': 'Сеть',

      'ctx.admin': 'Запуск от имени администратора',
      'ctx.closeWin': 'Закрыть окно',
      'ctx.defaultTitle': 'Приложение',
      'ctx.open': 'Открыть',
      'ctx.reveal': 'Расположение файла',
      'ctx.uninstall': 'Удалить…',

      'dock.clock': 'Календарь и время',
      'dock.ctrl': 'Сеть и громкость',
      'dock.lang': 'Переключить язык ввода',
      'dock.start': 'Пуск',
      'dock.toolbarAria': 'Панель задач dockdock',
      'dock.tray': 'Фоновые программы',

      'dockCtx.modeAlways': 'Показ: Всегда',
      'dockCtx.quit': 'Выход и панель Windows',
      'dockCtx.refreshApps': 'Пересканировать приложения',
      'dockCtx.refreshUsage': 'Обновить AI Usage',
      'dockCtx.refreshWin': 'Обновить окна',
      'dockCtx.settings': 'Настройки dockdock…',
      'dockCtx.sizeLarge': 'Размер: Крупный',

      'pal.blue': 'Сапфир',
      'pal.blueAria': 'Палитра Сапфир',
      'pal.clay': 'Терракота',
      'pal.clayAria': 'Палитра Терракота',
      'pal.iris': 'Лаванда',
      'pal.irisAria': 'Палитра Лаванда',
      'pal.sage': 'Шалфей',
      'pal.sageAria': 'Палитра Шалфей',

      'picker.aria': 'Окна приложения',
      'picker.title': 'Окна',

      'power.lock': 'Заблокировать',
      'power.quit': 'Выход из dockdock',
      'power.restart': 'Перезагрузка',
      'power.shutdown': 'Выключение',
      'power.sleep': 'Сон',
      'power.title': 'Питание',

      'settings.appearance': 'Внешний вид',
      'settings.aria': 'Настройки dockdock',
      'settings.autostart': 'Запускать вместе с Windows',
      'settings.autostartDesc': 'Добавляет dockdock в автозагрузку текущего пользователя',
      'settings.behavior': 'Поведение',
      'settings.closeAria': 'Закрыть настройки',
      'settings.closeTitle': 'Закрыть',
      'settings.configDir': 'Папка конфига',
      'settings.defaultWidget': 'Виджет по умолчанию',
      'settings.dockMode': 'Режим показа дока',
      'settings.hotkeyDesc': '— мгновенный выход и возврат стандартной панели Windows',
      'settings.interceptWin': 'Открывать Пуск по клавише Win',
      'settings.interceptWinDesc': 'Перехватывает одиночный и двойной Win, сочетания Win+E/R работают',
      'settings.language': 'Язык',
      'settings.languageAria': 'Язык интерфейса',
      'settings.modeAlways': 'Всегда',
      'settings.modeAutohide': 'Авто',
      'settings.modeFullscreen': 'Полный',
      'settings.modeSmart': 'Умный',
      'settings.palette': 'Палитра',
      'settings.paletteAria': 'Палитра Material You',
      'settings.quit': 'Выход и вернуть панель Windows',
      'settings.refreshUsage': 'Обновить AI Usage',
      'settings.replaceTaskbar': 'Заменять панель задач Windows',
      'settings.replaceTaskbarDesc': 'Скрывает стандартную панель и держит dockdock снизу',
      'settings.size': 'Размер',
      'settings.sizeAria': 'Размер панели',
      'settings.sizeCompact': 'Компакт',
      'settings.sizeLarge': 'Крупный',
      'settings.system': 'Система и безопасность',
      'settings.theme': 'Тема',
      'settings.themeAria': 'Тема оформления',
      'settings.themeDark': 'Тёмная',
      'settings.themeLight': 'Светлая',
      'settings.title': 'Настройки',
      'settings.winSettings': 'Параметры Windows',

      'start.allApps': 'Все приложения',
      'start.aria': 'Меню Пуск',
      'start.dropZone': 'В избранное',
      'start.dropZoneAria': 'Зона добавления в избранное',
      'start.empty': 'Ничего не найдено',
      'start.exit': 'Выход',
      'start.exitTitle': 'Выход из dockdock',
      'start.phone': 'Телефон',
      'start.phoneTitle': 'Связь с телефоном',
      'start.pinned': 'Закреплённые',
      'start.pinnedAria': 'Закреплённые приложения',
      'start.powerAria': 'Меню питания',
      'start.powerTitle': 'Питание',
      'start.searchAria': 'Поиск приложения',
      'start.searchClearAria': 'Очистить поиск',
      'start.searchClearTitle': 'Очистить',
      'start.searchPlaceholder': 'Поиск приложения…',
      'start.settingsAria': 'Настройки dockdock',
      'start.settingsTitle': 'Настройки dockdock',
      'start.uptime': 'Работает',
      'start.wifiAria': 'Параметры сети Wi-Fi',
      'start.wifiTitle': 'Сеть / Wi-Fi',

      'sys.aria': 'Системный монитор',
      'sys.collapse': 'Свернуть',
      'sys.collapseAria': 'Свернуть панель Система',
      'sys.cpu': 'Процессор',
      'sys.network': 'Сеть',
      'sys.ram': 'Память',
      'sys.refresh': 'Обновить',
      'sys.refreshAria': 'Обновить данные системы',
      'sys.sortCpuTitle': 'Показать топ по ЦП',
      'sys.sortRamTitle': 'Показать топ по памяти',
      'sys.taskmgr': 'Диспетчер задач',
      'sys.taskmgrAria': 'Открыть Диспетчер задач Windows',
      'sys.title': 'Система',
      'sys.uptimePlaceholder': 'Работает —',

      'tray.aria': 'Фоновые программы',
      'tray.title': 'Фоновые программы',

      'trayCtx.close': 'Закрыть',
      'trayCtx.defaultTitle': 'Приложение',
      'trayCtx.open': 'Открыть',
      'trayCtx.reveal': 'Расположение файла',

      'usage.aria': 'Подробные квоты AI Usage',
      'usage.collapse': 'Свернуть',
      'usage.collapseAria': 'Свернуть AI Usage',
      'usage.gemini5h': 'Gemini 5ч',
      'usage.geminiWeek': 'Gemini нед',
      'usage.refresh': 'Обновить',
      'usage.refreshAria': 'Обновить квоты AI Usage',
      'usage.tp5h': 'Claude / GPT · 5ч',
      'usage.tpWeek': 'Claude / GPT · неделя',
      'usage.win5h': '5ч',
      'usage.winWeek': 'Неделя',

      'widget.dotSysAria': 'Системный монитор',
      'widget.dotUsageAria': 'Квоты AI Usage',
      'widget.dotsAria': 'Переключение виджетов',
      'widget.toggleAria': 'Открыть виджет AI Usage и Система',
    },
    en: {
      'common.app': 'App',
      'common.window': 'Window',
      'common.process': 'Process',
      'common.close': 'Close',
      'common.closeItem': 'Close {name}',
      'common.noData': 'No data',
      'common.off': 'Off',
      'common.error': 'Error',
      'common.ok': 'OK',
      'common.gb': 'GB',
      'common.mb': 'MB',
      'common.kbps': 'KB/s',
      'common.mbps': 'MB/s',

      'size.compact': 'Compact',
      'size.glass': 'Large',
      'size.label': 'Size: {label}',

      'dockMode.smart': 'Smart',
      'dockMode.fullscreen': 'Fullscreen',
      'dockMode.autohide': 'Auto-hide',
      'dockMode.always': 'Always',
      'dockMode.ctx': 'Show: {label}',
      'dockMode.aria': 'Dock visibility mode: {label}',
      'dockMode.toast': 'Dock mode: {label}',

      'widget.openUsage': 'Open AI Usage quotas',
      'widget.openSys': 'Open system monitor',

      'drag.fav': 'Favorites',
      'drag.dropToAdd': 'Drop to add',
      'drag.addedFav': 'Added to favorites: {name}',
      'drag.shortcutCreated': 'Desktop shortcut created: {name}',

      'ctx.pinDock': 'Pin to dock',
      'ctx.unpinDock': 'Unpin from dock',
      'ctx.pinStart': 'Pin to top',
      'ctx.unpinStart': 'Unpin from top',
      'ctx.adminToast': 'Running as administrator: {name}',
      'ctx.dockUpdated': 'Dock updated: {name}',
      'ctx.menuUpdated': 'Menu updated: {name}',
      'ctx.uninstallerStarted': 'Uninstaller launched',
      'ctx.windowsRefreshed': 'Window list refreshed',
      'ctx.appsFound': 'Apps found: {count}',
      'ctx.closed': 'Closed: {name}',
      'ctx.closeFailed': 'Could not close',

      'tray.empty': 'No active windows',

      'sys.threads': '{count} thr.',
      'sys.processes': '{count} proc.',
      'sys.uptime': 'Uptime {value}',
      'sys.diskFree': '{free} free of {total} GB',
      'sys.topCpu': 'Top by CPU',
      'sys.topRam': 'Top by memory',
      'sys.offline': 'Offline',
      'sys.uptimeDays': '{d}d {h}h',
      'sys.uptimeHrs': '{h}h {m}m',

      'ctrl.connected': 'Connected',
      'ctrl.notConnected': 'Not connected',
      'ctrl.offline': 'Offline',
      'ctrl.checking': 'Checking…',
      'ctrl.masterVolume': 'Master volume',
      'ctrl.appsTitle': 'Apps',
      'ctrl.noAudio': 'No active audio sources',
      'ctrl.muteApp': 'Mute {name}',
      'ctrl.unmuteApp': 'Unmute {name}',
      'ctrl.volumeApp': 'Volume for {name}',
      'ctrl.muteFailed': 'Could not toggle mute',
      'ctrl.systemSounds': 'System Sounds',

      'cal.weekdays': ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'],

      'usage.5h': '5h',
      'usage.5hReset': '5h · reset {time}',
      'usage.weekly': 'Weekly',
      'usage.weeklyReset': 'Weekly · reset {time}',
      'usage.g5': 'Gemini 5h',
      'usage.g5Reset': 'Gemini 5h · {time}',
      'usage.gw': 'Gemini weekly',
      'usage.gwReset': 'Gemini weekly · {time}',
      'usage.t5': 'Claude / GPT · 5h',
      'usage.t5Reset': 'Claude / GPT · 5h · {time}',
      'usage.tw': 'Claude / GPT · weekly',
      'usage.twReset': 'Claude / GPT · wk · {time}',
      'usage.updatedAt': 'Updated {time}',
      'usage.updating': 'Updating…',
      'usage.refreshed': 'AI Usage quotas updated',
      'usage.refreshError': 'Failed to refresh quotas',
      'usage.resetNow': 'resetting now',
      'usage.cdDays': '{d}d {h}h',
      'usage.cdHrs': '{h}h {m}m',
      'usage.cdMins': '{m}m',

      'toast.settingFailed': 'Could not change setting',
      'toast.phoneNotFound': 'Phone Link app not found',
      'toast.initError': 'Initialization error: {err}',
      'toast.langSwitched': 'Language: English',

      // --- Static HTML keys (ui/index.html data-i18n*) ---
      'cal.aria': 'Calendar',
      'cal.next': 'Next month',
      'cal.prev': 'Previous month',
      'cal.today': 'Today',
      'cal.todayAria': 'Jump to today',
      'cal.wd0': 'Mo',
      'cal.wd1': 'Tu',
      'cal.wd2': 'We',
      'cal.wd3': 'Th',
      'cal.wd4': 'Fr',
      'cal.wd5': 'Sa',
      'cal.wd6': 'Su',

      'ctrl.apps': 'Apps',
      'ctrl.appsEmpty': 'No active audio sources',
      'ctrl.aria': 'Control Center',
      'ctrl.masterVol': 'Master volume',
      'ctrl.muteAria': 'Mute or unmute',
      'ctrl.muteTitle': 'Mute / Unmute',
      'ctrl.netChecking': 'Checking…',
      'ctrl.netOpen': 'Settings',
      'ctrl.netTitle': 'Network',

      'ctx.admin': 'Run as administrator',
      'ctx.closeWin': 'Close window',
      'ctx.defaultTitle': 'App',
      'ctx.open': 'Open',
      'ctx.reveal': 'Open file location',
      'ctx.uninstall': 'Uninstall…',

      'dock.clock': 'Calendar and time',
      'dock.ctrl': 'Network and volume',
      'dock.lang': 'Switch input language',
      'dock.start': 'Start',
      'dock.toolbarAria': 'dockdock taskbar',
      'dock.tray': 'Background apps',

      'dockCtx.modeAlways': 'Show: Always',
      'dockCtx.quit': 'Quit & restore Windows taskbar',
      'dockCtx.refreshApps': 'Rescan apps',
      'dockCtx.refreshUsage': 'Refresh AI Usage',
      'dockCtx.refreshWin': 'Refresh windows',
      'dockCtx.settings': 'dockdock settings…',
      'dockCtx.sizeLarge': 'Size: Large',

      'pal.blue': 'Sapphire',
      'pal.blueAria': 'Sapphire palette',
      'pal.clay': 'Terracotta',
      'pal.clayAria': 'Terracotta palette',
      'pal.iris': 'Lavender',
      'pal.irisAria': 'Lavender palette',
      'pal.sage': 'Sage',
      'pal.sageAria': 'Sage palette',

      'picker.aria': 'App windows',
      'picker.title': 'Windows',

      'power.lock': 'Lock',
      'power.quit': 'Quit dockdock',
      'power.restart': 'Restart',
      'power.shutdown': 'Shut down',
      'power.sleep': 'Sleep',
      'power.title': 'Power',

      'settings.appearance': 'Appearance',
      'settings.aria': 'dockdock settings',
      'settings.autostart': 'Start with Windows',
      'settings.autostartDesc': 'Adds dockdock to current user startup',
      'settings.behavior': 'Behavior',
      'settings.closeAria': 'Close settings',
      'settings.closeTitle': 'Close',
      'settings.configDir': 'Config folder',
      'settings.defaultWidget': 'Default widget',
      'settings.dockMode': 'Dock visibility mode',
      'settings.hotkeyDesc': '— instant exit and restore Windows taskbar',
      'settings.interceptWin': 'Open Start with Win key',
      'settings.interceptWinDesc': 'Captures single and double Win tap; Win+E/R keep working',
      'settings.language': 'Language',
      'settings.languageAria': 'Interface language',
      'settings.modeAlways': 'Always',
      'settings.modeAutohide': 'Auto',
      'settings.modeFullscreen': 'Full',
      'settings.modeSmart': 'Smart',
      'settings.palette': 'Palette',
      'settings.paletteAria': 'Material You palette',
      'settings.quit': 'Quit & restore Windows taskbar',
      'settings.refreshUsage': 'Refresh AI Usage',
      'settings.replaceTaskbar': 'Replace Windows taskbar',
      'settings.replaceTaskbarDesc': 'Hides the standard taskbar and pins dockdock at the bottom',
      'settings.size': 'Size',
      'settings.sizeAria': 'Dock size',
      'settings.sizeCompact': 'Compact',
      'settings.sizeLarge': 'Large',
      'settings.system': 'System and safety',
      'settings.theme': 'Theme',
      'settings.themeAria': 'Color theme',
      'settings.themeDark': 'Dark',
      'settings.themeLight': 'Light',
      'settings.title': 'Settings',
      'settings.winSettings': 'Windows Settings',

      'start.allApps': 'All apps',
      'start.aria': 'Start menu',
      'start.dropZone': 'Favorites',
      'start.dropZoneAria': 'Drop zone to add to favorites',
      'start.empty': 'No results',
      'start.exit': 'Quit',
      'start.exitTitle': 'Quit dockdock',
      'start.phone': 'Phone',
      'start.phoneTitle': 'Phone Link',
      'start.pinned': 'Pinned',
      'start.pinnedAria': 'Pinned apps',
      'start.powerAria': 'Power menu',
      'start.powerTitle': 'Power',
      'start.searchAria': 'Search apps',
      'start.searchClearAria': 'Clear search',
      'start.searchClearTitle': 'Clear',
      'start.searchPlaceholder': 'Search apps…',
      'start.settingsAria': 'dockdock settings',
      'start.settingsTitle': 'dockdock settings',
      'start.uptime': 'Uptime',
      'start.wifiAria': 'Wi-Fi network settings',
      'start.wifiTitle': 'Network / Wi-Fi',

      'sys.aria': 'System monitor',
      'sys.collapse': 'Collapse',
      'sys.collapseAria': 'Collapse System panel',
      'sys.cpu': 'Processor',
      'sys.network': 'Network',
      'sys.ram': 'Memory',
      'sys.refresh': 'Refresh',
      'sys.refreshAria': 'Refresh system stats',
      'sys.sortCpuTitle': 'Show top by CPU',
      'sys.sortRamTitle': 'Show top by memory',
      'sys.taskmgr': 'Task Manager',
      'sys.taskmgrAria': 'Open Windows Task Manager',
      'sys.title': 'System',
      'sys.uptimePlaceholder': 'Uptime —',

      'tray.aria': 'Background apps',
      'tray.title': 'Background apps',

      'trayCtx.close': 'Close',
      'trayCtx.defaultTitle': 'App',
      'trayCtx.open': 'Open',
      'trayCtx.reveal': 'Open file location',

      'usage.aria': 'Detailed AI Usage quotas',
      'usage.collapse': 'Collapse',
      'usage.collapseAria': 'Collapse AI Usage',
      'usage.gemini5h': 'Gemini 5h',
      'usage.geminiWeek': 'Gemini wk',
      'usage.refresh': 'Refresh',
      'usage.refreshAria': 'Refresh AI Usage quotas',
      'usage.tp5h': 'Claude / GPT · 5h',
      'usage.tpWeek': 'Claude / GPT · weekly',
      'usage.win5h': '5h',
      'usage.winWeek': 'Weekly',

      'widget.dotSysAria': 'System monitor',
      'widget.dotUsageAria': 'AI Usage quotas',
      'widget.dotsAria': 'Switch widgets',
      'widget.toggleAria': 'Open AI Usage & System widget',
    },
  };

  const FRIENDLY_NAMES_EN = {
    'проводник': 'File Explorer',
    'службы windows': 'Windows Services',
    'терминал': 'Terminal',
    'диспетчер задач': 'Task Manager',
    'поиск': 'Search',
    'пуск': 'Start',
    'параметры': 'Settings',
    'системные звуки': 'System Sounds',
    'блокнот': 'Notepad',
    'калькулятор': 'Calculator',
    'панель управления': 'Control Panel',
    'ножницы': 'Snipping Tool',
    'фотографии': 'Photos',
    'связь с телефоном': 'Phone Link',
    'браузер': 'Browser',
  };

  let currentLang = 'ru';

  function t(key, vars = null) {
    const pack = I18N[currentLang] || I18N.ru;
    let val = pack[key] !== undefined ? pack[key] : (I18N.ru[key] !== undefined ? I18N.ru[key] : key);
    if (typeof val !== 'string' || !vars) return val;
    return val.replace(/\{(\w+)\}/g, (_, k) => (vars[k] !== undefined ? String(vars[k]) : `{${k}}`));
  }

  function localizeProcessName(name) {
    const raw = String(name || '').trim();
    if (!raw) return t('common.process');
    if (currentLang === 'en') {
      const mapped = FRIENDLY_NAMES_EN[raw.toLowerCase()];
      if (mapped) return mapped;
    }
    return raw;
  }

  function localizeAudioSessionName(s) {
    if (!s) return t('common.app');
    if (String(s.session_id) === 'sys:sounds') return t('ctrl.systemSounds');
    return localizeProcessName(s.name || s.exe_name || t('common.app'));
  }

  function localizeBackendMsg(msg) {
    const s = String(msg || '');
    if (currentLang !== 'en' || !s) return s;
    const exact = [
      ['Нет прав для закрытия системного процесса', 'No permission to close a system process'],
      ['Не удалось закрыть окно', 'Could not close the window'],
      ['Не удалось закрыть процесс', 'Could not close the process'],
      ['Деинсталлятор запущен', 'Uninstaller launched'],
      ['Ярлык уже существует на рабочем столе', 'Shortcut already exists on the desktop'],
      ['Автоупорядочивание', 'Auto-arrange'],
    ];
    for (const [ru, en] of exact) {
      if (s === ru) return en;
    }
    if (/автоупорядоч/i.test(s)) {
      return 'Shortcut created (Desktop auto-arrange is enabled)';
    }
    if (/^Ярлык создан на рабочем столе:/i.test(s)) {
      return s.replace(/^Ярлык создан на рабочем столе:/i, 'Desktop shortcut created:');
    }
    if (/уже существует/i.test(s)) {
      return 'Shortcut already exists on the desktop';
    }
    if (/нет прав/i.test(s)) {
      return 'Permission denied (system process)';
    }
    if (/не удалось открыть папку/i.test(s)) {
      return 'Could not open folder';
    }
    if (/не найден/i.test(s)) {
      return 'Item not found';
    }
    return s;
  }

  function getDockModeLabel(mode) {
    return t(`dockMode.${VALID_DOCK_MODES.has(mode) ? mode : 'smart'}`);
  }

  function applyStaticI18n() {
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.getAttribute('data-i18n');
      if (!key) return;
      const val = t(key);
      if (typeof val === 'string' && val !== key) el.textContent = val;
    });
    document.querySelectorAll('[data-i18n-aria]').forEach((el) => {
      const key = el.getAttribute('data-i18n-aria');
      if (!key) return;
      const val = t(key);
      if (typeof val === 'string' && val !== key) el.setAttribute('aria-label', val);
    });
    document.querySelectorAll('[data-i18n-title]').forEach((el) => {
      const key = el.getAttribute('data-i18n-title');
      if (!key) return;
      const val = t(key);
      if (typeof val === 'string' && val !== key) el.setAttribute('title', val);
    });
    document.querySelectorAll('[data-i18n-placeholder]').forEach((el) => {
      const key = el.getAttribute('data-i18n-placeholder');
      if (!key) return;
      const val = t(key);
      if (typeof val === 'string' && val !== key) el.setAttribute('placeholder', val);
    });
  }

  function applyLanguage(lang, { persist = false } = {}) {
    const next = lang === 'en' ? 'en' : 'ru';
    const changed = next !== currentLang;
    currentLang = next;
    document.documentElement.lang = currentLang;

    document.querySelectorAll('.seg-btn[data-lang]').forEach((btn) => {
      const isSel = btn.getAttribute('data-lang') === currentLang;
      btn.classList.toggle('active', isSel);
      btn.setAttribute('aria-pressed', String(isSel));
    });

    applyStaticI18n();
    applySizeMode(sizeMode);
    applyDockMode(dockMode);
    applyActiveWidget(activeWidget, false);
    updateClock();
    renderCalendar(0);
    renderSystem();
    if (sysDetailState) {
      renderSystemDetail(sysDetailState, false);
    } else {
      if (sysCpuCores) sysCpuCores.textContent = t('sys.threads', { count: '—' });
      if (sysRamGb) sysRamGb.textContent = `— / — ${t('common.gb')}`;
      if (sysDiskSub) sysDiskSub.textContent = t('sys.diskFree', { free: '—', total: '—' });
      if (sysNetRx) sysNetRx.textContent = `0 ${t('common.kbps')}`;
      if (sysNetTx) sysNetTx.textContent = `0 ${t('common.kbps')}`;
    }
    setSysSortMode(sysSortMode);
    if (usageState) {
      renderUsage(usageState);
    } else {
      updateUsageCountdowns();
      const updEl = document.getElementById('usage-updated');
      if (updEl) updEl.textContent = t('usage.updating');
    }
    renderControlPanel();
    if (ctrlAppsList) renderAudioSessions();
    if (startDropZoneLbl) startDropZoneLbl.textContent = t('drag.fav');
    if (ctxTarget) {
      const isPinnedDock = pinnedDock.some((e) => e.path.toLowerCase() === (ctxTarget.entry?.path || '').toLowerCase());
      const isPinnedStart = pinnedStart.some((e) => e.path.toLowerCase() === (ctxTarget.entry?.path || '').toLowerCase());
      ctxPinDock.textContent = t(isPinnedDock ? 'ctx.unpinDock' : 'ctx.pinDock');
      ctxPinStart.textContent = t(isPinnedStart ? 'ctx.unpinStart' : 'ctx.pinStart');
    }
    if (activePopup === 'tray') renderTray(false);

    if (persist && changed) {
      invoke?.('set_language', { language: currentLang }).catch(() => {});
      showToast(t('toast.langSwitched'));
    }
  }

  // ---------- DOM REFS ----------
  const stage = document.getElementById('stage');
  const toastEl = document.getElementById('toast');
  const bottomRow = document.getElementById('bottom-row');

  const dockShell = document.getElementById('dock-shell');
  const dockContent = document.getElementById('dock-content');
  const dockIconsWrap = document.getElementById('dock-icons');
  const dockAppsList = document.getElementById('dock-apps-list');
  const dockStartBtn = document.getElementById('dock-start');

  const dockTrayBtn = document.getElementById('dock-tray-btn');
  const trayChev = document.getElementById('tray-chev');
  const dockLangBtn = document.getElementById('dock-lang-btn');
  const dockCtrlBtn = document.getElementById('dock-ctrl-btn');
  const trayNetIco = document.getElementById('tray-net-ico');
  const trayVolIco = document.getElementById('tray-vol-ico');
  const dockClockBtn = document.getElementById('dock-clock-btn');
  const trayTime = document.getElementById('tray-time');
  const trayDate = document.getElementById('tray-date');

  const startPanel = document.getElementById('start-panel');
  const appSearch = document.getElementById('app-search');
  const searchEnterHint = document.getElementById('search-enter-hint');
  const searchClear = document.getElementById('search-clear');
  const startDropZone = document.getElementById('start-drop-zone');
  const startDropZoneLbl = document.getElementById('start-drop-zone-lbl');
  const startPinnedBlock = startPanel?.querySelector('.start-pinned-block') || null;
  const startPinnedCount = document.getElementById('start-pinned-count');
  const startGridTop = document.getElementById('start-grid-top');
  const startRestLabel = document.getElementById('start-rest-label');
  const startGridRest = document.getElementById('start-grid-rest');
  const startEmpty = document.getElementById('start-empty');

  const dragGhost = document.getElementById('drag-ghost');
  const dragGhostIcon = document.getElementById('drag-ghost-icon');
  let dragTiltTimer = null;

  const statCpu = document.getElementById('stat-cpu');
  const statRam = document.getElementById('stat-ram');
  const statUptime = document.getElementById('stat-uptime');

  const ctxMenu = document.getElementById('ctx-menu');
  const ctxTitle = document.getElementById('ctx-title');
  const ctxPinDock = document.getElementById('ctx-pin-dock');
  const ctxPinStart = document.getElementById('ctx-pin-start');
  const ctxCloseWin = document.getElementById('ctx-close-win');

  const dockCtxMenu = document.getElementById('dock-ctx-menu');
  const trayCtxMenu = document.getElementById('tray-ctx-menu');
  const trayCtxTitle = document.getElementById('tray-ctx-title');
  const trayPanel = document.getElementById('tray-panel');
  const trayCount = document.getElementById('tray-count');
  const trayList = document.getElementById('tray-list');

  const controlPanel = document.getElementById('control-panel');
  const ctrlNetTile = controlPanel?.querySelector('.ctrl-row') || null;
  const ctrlNetIcon = document.getElementById('ctrl-net-icon');
  const ctrlNetTitle = document.getElementById('ctrl-net-title');
  const ctrlNetSub = document.getElementById('ctrl-net-sub');
  const ctrlMuteBtn = document.getElementById('ctrl-mute-btn');
  const ctrlVolSlider = document.getElementById('ctrl-vol-slider');
  const ctrlVolVal = document.getElementById('ctrl-vol-val');
  const ctrlAppsList = document.getElementById('ctrl-app-sessions') || document.getElementById('ctrl-apps-list');
  const ctrlAppsEmpty = document.getElementById('ctrl-apps-empty');
  const ctrlAppsCount = document.getElementById('ctrl-apps-count');

  const settingsPanel = document.getElementById('settings-panel');
  const settingsClose = document.getElementById('settings-close');
  const setReplaceTaskbar = document.getElementById('set-replace-taskbar');
  const setInterceptWin = document.getElementById('set-intercept-win');
  const setAutostart = document.getElementById('set-autostart');
  const setOpenWinSettings = document.getElementById('set-open-win-settings');
  const setOpenConfigDir = document.getElementById('set-open-config-dir');
  const setRefreshUsage = document.getElementById('set-refresh-usage');
  const setQuit = document.getElementById('set-quit');

  const calendarPanel = document.getElementById('calendar-panel');
  const calMonthTitle = document.getElementById('cal-month-title');
  const calDays = document.getElementById('cal-days');

  const powerPanel = document.getElementById('power-panel');
  const btnStartPower = document.getElementById('btn-start-power');

  const winPickerPanel = document.getElementById('win-picker-panel');
  const winPickerTitle = document.getElementById('win-picker-title');
  const winPickerCount = document.getElementById('win-picker-count');
  const winPickerList = document.getElementById('win-picker-list');

  const widgetSlot = document.getElementById('widget-slot');
  const widgetBarToggle = document.getElementById('widget-bar-toggle');
  const widgetDotUsage = document.getElementById('widget-dot-usage');
  const widgetDotSys = document.getElementById('widget-dot-sys');

  const usageMorph = document.getElementById('usage-morph');
  const usageSheet = document.getElementById('usage-sheet');
  const usageSheetInitiallyHidden = usageSheet ? usageSheet.classList.contains('hidden') : false;
  const usageRefresh = document.getElementById('usage-refresh');
  const usageCollapse = document.getElementById('usage-collapse');

  const sysMorph = document.getElementById('sys-morph');
  const sysSheet = document.getElementById('sys-sheet');
  const sysSheetInitiallyHidden = sysSheet ? sysSheet.classList.contains('hidden') : false;
  const sysRefresh = document.getElementById('sys-refresh');
  const sysOpenTaskmgr = document.getElementById('sys-open-taskmgr');
  const sysCollapse = document.getElementById('sys-collapse');
  const sysCardCpu = document.getElementById('sys-card-cpu');
  const sysCardRam = document.getElementById('sys-card-ram');
  const sysTopTitle = document.getElementById('sys-top-title');
  const sysCpuCores = document.getElementById('sys-cpu-cores');
  const sysCpuPct = document.getElementById('sys-cpu-pct');
  const sysCpuSpark = document.getElementById('sys-cpu-spark');
  const sysRamGb = document.getElementById('sys-ram-gb');
  const sysRamPct = document.getElementById('sys-ram-pct');
  const sysRamSpark = document.getElementById('sys-ram-spark');
  const sysDiskLabel = document.getElementById('sys-disk-label');
  const sysDiskPct = document.getElementById('sys-disk-pct');
  const sysDiskSub = document.getElementById('sys-disk-sub');
  const sysNetType = document.getElementById('sys-net-type');
  const sysNetRx = document.getElementById('sys-net-rx');
  const sysNetTx = document.getElementById('sys-net-tx');
  const sysProcCount = document.getElementById('sys-proc-count');
  const sysTopProcs = document.getElementById('sys-top-procs');
  const sysUptime = document.getElementById('sys-uptime');
  const sysMiniCpu = document.getElementById('sys-mini-cpu');
  const sysMiniRam = document.getElementById('sys-mini-ram');
  const sysMiniDotCpu = document.getElementById('sys-mini-dot-cpu');
  const sysMiniDotRam = document.getElementById('sys-mini-dot-ram');

  const btnSizeToggle = document.getElementById('btn-size-toggle');
  const sizeToggleLbl = document.getElementById('size-toggle-lbl');
  const dockCtxSize = document.getElementById('dock-ctx-size');
  const btnDockMode = document.getElementById('btn-dock-mode');
  const dockModeLbl = document.getElementById('dock-mode-lbl');
  const dockCtxMode = document.getElementById('dock-ctx-mode');

  // ---------- STATE ----------
  const DOCK_MODES = ['smart', 'fullscreen', 'autohide', 'always'];
  const VALID_DOCK_MODES = new Set(DOCK_MODES);
  const ruCollator = new Intl.Collator('ru-RU', { sensitivity: 'base', numeric: true });

  let sizeMode = 'compact'; // 'compact' | 'glass'
  let paletteMode = 'blue'; // 'blue' | 'sage' | 'clay' | 'iris'
  let themeMode = 'dark';   // 'dark' | 'light'
  let dockMode = 'smart';   // 'smart' | 'fullscreen' | 'autohide' | 'always'
  let activeWidget = 'usage'; // 'usage' | 'sys'
  let sysSortMode = 'ram';    // 'ram' | 'cpu'
  let widgetWheelLock = false;
  let widgetWheelTimer = null;
  let dockHidden = false;
  let dockSuspendTimer = null;
  let themeTransTimer = null;
  let winKeyEnabled = false;
  let dragState = null; // { entry, isPinned, startX, startY, active, pointerId }
  let justDragged = false;

  const lastPctMap = new Map();
  const usageBarTargets = new Map();
  const countUpRafs = new Map();
  const launchBounceTimers = new WeakMap();
  const swatchPopTimers = new WeakMap();
  const cardPulseTimers = new WeakMap();
  const spinOnceTimers = new WeakMap();
  const SPARK_MAX = 30;
  const cpuHistory = [];
  const ramHistory = [];
  let sysDetailTimer = null;
  let sysDetailState = null;
  let sysCpuWarmupDone = false;
  let sysCpuWarmupTimer = null;
  let sysProcFadeTimer = null;
  let usageExpanded = false;
  let sysExpanded = false;

  let audioSessions = [];
  let audioPollTimer = null;
  let draggingSessionId = null;
  let audioRenderDeferred = false;
  const sessionVolTimers = new Map();
  const sessionVolPending = new Map();

  let pinnedDock = [];
  let pinnedStart = [];
  let installedApps = [];
  let runningWindows = [];
  let iconCache = new Map(); // path -> dataUri | null
  let iconQueue = new Set();
  let iconBatchTimer = null;

  let systemState = {
    cpu_percent: 0,
    ram_percent: 0,
    uptime_seconds: 0,
    lang_code: 'ru',
    lang_label: '',
    volume_percent: 50,
    muted: false,
    net_type: 'wifi',
  };
  let usageState = null;
  let activePopup = null; // null | 'start' | 'tray' | 'usage' | 'control' | 'calendar' | 'power' | 'picker'
  let ctxTarget = null; // { entry, hwnd? }
  let trayCtxTarget = null; // window object
  let toastTimer = null;
  let lastAppsScanAt = Date.now();
  let calCursor = new Date();
  let calYear = calCursor.getFullYear();
  let calMonth = calCursor.getMonth();
  let volumeDragging = false;
  let calSlideTimer = null;
  let volNudgeTimer = null;
  let hitSyncRaf = null;
  let hitSyncToken = 0;

  // Per-element animation lifecycle state
  const popupTimers = new WeakMap();
  const popupAnimHandlers = new WeakMap();

  // ---------- ICONS SVG ----------
  const SVG_WIFI = `<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M5 12.55a11 11 0 0 1 14 0"/><path d="M8.5 16a6 6 0 0 1 7 0"/><circle cx="12" cy="19.5" r="0.9" fill="currentColor"/></svg>`;
  const SVG_ETH = `<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/></svg>`;
  const SVG_OFFLINE = `<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M2 2l20 20"/><path d="M8.5 16a6 6 0 0 1 5.5-1.2"/><path d="M5 12.55a11 11 0 0 1 5.5-2.5"/><path d="M16.7 11a11 11 0 0 1 2.3 1.55"/><circle cx="12" cy="19.5" r="0.9" fill="currentColor"/></svg>`;
  const SVG_VOL_ON = `<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5L6 9H2v6h4l5 4V5z"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/></svg>`;
  const SVG_VOL_LOW = `<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5L6 9H2v6h4l5 4V5z"/><path d="M15.5 10a3 3 0 0 1 0 4"/></svg>`;
  const SVG_VOL_MUTE = `<svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5L6 9H2v6h4l5 4V5z"/><line x1="22" y1="9" x2="16" y2="15"/><line x1="16" y1="9" x2="22" y2="15"/></svg>`;

  // ---------- APPEARANCE (PALETTE / THEME / SIZE) ----------
  function triggerThemeTransition() {
    if (reducedMotion.matches) return;
    const root = document.documentElement;
    root.classList.add('theme-transitioning');
    clearTimeout(themeTransTimer);
    themeTransTimer = setTimeout(() => {
      root.classList.remove('theme-transitioning');
    }, THEME_TRANSITION_MS);
  }

  function applyAppearance(palette, theme, animate = true) {
    const nextPal = VALID_PALETTES.has(palette) ? palette : 'blue';
    const nextTheme = theme === 'light' ? 'light' : 'dark';
    const changed = nextPal !== paletteMode || nextTheme !== themeMode;

    if (changed && animate) {
      triggerThemeTransition();
    }

    paletteMode = nextPal;
    themeMode = nextTheme;

    const b = document.body;
    b.classList.remove('pal-blue', 'pal-sage', 'pal-clay', 'pal-iris');
    b.classList.add(`pal-${paletteMode}`);
    b.classList.toggle('theme-light', themeMode === 'light');
    b.classList.toggle('theme-dark', themeMode === 'dark');
    document.documentElement.style.colorScheme = themeMode;

    document.querySelectorAll('.pal-swatch-btn[data-palette]').forEach((btn) => {
      const isSel = btn.getAttribute('data-palette') === paletteMode;
      btn.classList.toggle('active', isSel);
      btn.setAttribute('aria-pressed', String(isSel));
    });

    document.querySelectorAll('.seg-btn[data-theme]').forEach((btn) => {
      const isSel = btn.getAttribute('data-theme') === themeMode;
      btn.classList.toggle('active', isSel);
      btn.setAttribute('aria-pressed', String(isSel));
    });
  }

  function applySizeMode(mode) {
    sizeMode = mode === 'glass' ? 'glass' : 'compact';
    document.body.classList.toggle('size-glass', sizeMode === 'glass');
    if (sizeToggleLbl) {
      sizeToggleLbl.textContent = t(sizeMode === 'glass' ? 'size.glass' : 'size.compact');
    }
    if (btnSizeToggle) {
      btnSizeToggle.setAttribute('aria-pressed', String(sizeMode === 'glass'));
    }
    if (dockCtxSize) {
      const nextLbl = t(sizeMode === 'glass' ? 'size.compact' : 'size.glass');
      dockCtxSize.textContent = t('size.label', { label: nextLbl });
    }
    document.querySelectorAll('.seg-btn[data-size]').forEach((btn) => {
      const isSel = btn.getAttribute('data-size') === sizeMode;
      btn.classList.toggle('active', isSel);
      btn.setAttribute('aria-pressed', String(isSel));
    });
    scheduleHitRectSync(320);
  }

  async function setSizeMode(next) {
    const normalized = next === 'glass' ? 'glass' : 'compact';
    if (normalized === sizeMode) return;
    applySizeMode(normalized);
    try {
      await invoke?.('set_size_mode', { mode: normalized });
    } catch (_) {}
    showToast(t('size.label', { label: t(normalized === 'glass' ? 'size.glass' : 'size.compact') }));
  }

  async function toggleSizeMode() {
    const next = sizeMode === 'glass' ? 'compact' : 'glass';
    await setSizeMode(next);
  }

  function applyDockMode(mode) {
    dockMode = VALID_DOCK_MODES.has(mode) ? mode : 'smart';
    const label = getDockModeLabel(dockMode);
    if (dockModeLbl) dockModeLbl.textContent = label;
    if (dockCtxMode) dockCtxMode.textContent = t('dockMode.ctx', { label });
    if (btnDockMode) btnDockMode.setAttribute('aria-label', t('dockMode.aria', { label }));
    document.querySelectorAll('.seg-btn[data-dock-mode]').forEach((btn) => {
      const isSel = btn.getAttribute('data-dock-mode') === dockMode;
      btn.classList.toggle('active', isSel);
      btn.setAttribute('aria-pressed', String(isSel));
    });
  }

  async function setDockMode(mode) {
    const next = VALID_DOCK_MODES.has(mode) ? mode : 'smart';
    if (next === dockMode) return;
    applyDockMode(next);
    try {
      const saved = await invoke?.('set_dock_mode', { mode: next });
      if (saved && VALID_DOCK_MODES.has(saved)) applyDockMode(saved);
    } catch (_) {}
    showToast(t('dockMode.toast', { label: getDockModeLabel(dockMode) }));
  }

  async function cycleDockMode() {
    const idx = DOCK_MODES.indexOf(dockMode);
    const next = DOCK_MODES[(idx + 1) % DOCK_MODES.length];
    await setDockMode(next);
  }

  function applyActiveWidget(widget, persist = false) {
    const next = widget === 'sys' ? 'sys' : 'usage';
    const changed = next !== activeWidget;
    activeWidget = next;

    if (widgetSlot) widgetSlot.dataset.activeWidget = activeWidget;
    widgetDotUsage?.classList.toggle('active', activeWidget === 'usage');
    widgetDotUsage?.setAttribute('aria-pressed', String(activeWidget === 'usage'));
    widgetDotSys?.classList.toggle('active', activeWidget === 'sys');
    widgetDotSys?.setAttribute('aria-pressed', String(activeWidget === 'sys'));

    if (widgetBarToggle) {
      const ariaTxt = t(activeWidget === 'usage' ? 'widget.openUsage' : 'widget.openSys');
      widgetBarToggle.dataset.activeWidget = activeWidget;
      widgetBarToggle.setAttribute('aria-controls', activeWidget === 'usage' ? 'usage-sheet' : 'sys-sheet');
      widgetBarToggle.setAttribute('aria-label', ariaTxt);
      widgetBarToggle.setAttribute('title', ariaTxt);
      widgetBarToggle.setAttribute('aria-expanded', String(activePopup === activeWidget));
    }

    document.querySelectorAll('.seg-btn[data-active-widget]').forEach((btn) => {
      const isSel = btn.getAttribute('data-active-widget') === activeWidget;
      btn.classList.toggle('active', isSel);
      btn.setAttribute('aria-pressed', String(isSel));
    });

    if (persist && changed) {
      invoke?.('set_active_widget', { widget: activeWidget }).catch(() => {});
    }
    syncHitRects();
  }

  function toggleActiveWidgetByWheel() {
    if (widgetWheelLock) return;
    widgetWheelLock = true;
    clearTimeout(widgetWheelTimer);
    widgetWheelTimer = setTimeout(() => { widgetWheelLock = false; }, 190);
    const next = activeWidget === 'usage' ? 'sys' : 'usage';
    applyActiveWidget(next, true);
  }

  function applySwitchState(el, checked) {
    if (!el) return;
    const on = Boolean(checked);
    el.setAttribute('aria-checked', String(on));
    el.classList.toggle('active', on);
  }

  function bindSwitch(el, cmd, onSuccess) {
    el?.addEventListener('click', async (e) => {
      e.stopPropagation();
      const prev = el.getAttribute('aria-checked') === 'true';
      const next = !prev;
      applySwitchState(el, next);
      if (!invoke) return;
      try {
        const res = await invoke(cmd, { enabled: next });
        const effective = typeof res === 'boolean' ? res : next;
        applySwitchState(el, effective);
        onSuccess?.(effective);
      } catch (err) {
        applySwitchState(el, prev);
        showToast(String(err) || t('toast.settingFailed'));
      }
    });
  }

  function setDockVisibility(hidden) {
    const nextHidden = Boolean(hidden);
    if (nextHidden === dockHidden) return;
    dockHidden = nextHidden;

    if (dockHidden) {
      clearTimeout(dockSuspendTimer);
      clearNeighborCushion();
      bottomRow?.classList.add('dock-hidden');
      syncHitRects();
      // Pause infinite/idle transitions only after exit animation finishes
      dockSuspendTimer = setTimeout(() => {
        if (dockHidden) document.body.classList.add('dock-suspended');
      }, reducedMotion.matches ? 0 : 260);
    } else {
      clearTimeout(dockSuspendTimer);
      document.body.classList.remove('dock-suspended');
      bottomRow?.classList.remove('dock-hidden');
      scheduleHitRectSync(380);
    }
  }

  // ---------- EXPRESSIVE MICRO-INTERACTIONS ----------
  function clearNeighborCushion() {
    dockIconsWrap?.querySelectorAll('.dock-icon').forEach((icon) => {
      icon.style.removeProperty('--cushion-x');
    });
  }

  function applyNeighborCushion(hoveredIcon) {
    if (!hoveredIcon || reducedMotion.matches || dockHidden) {
      clearNeighborCushion();
      return;
    }
    const icons = Array.from(dockIconsWrap.querySelectorAll('.dock-icon'));
    const idx = icons.indexOf(hoveredIcon);
    icons.forEach((icon, i) => {
      if (i === idx - 1) {
        icon.style.setProperty('--cushion-x', '-3px');
      } else if (i === idx + 1) {
        icon.style.setProperty('--cushion-x', '3px');
      } else {
        icon.style.removeProperty('--cushion-x');
      }
    });
  }

  function triggerLaunchBounce(el) {
    if (!el || reducedMotion.matches || dockHidden) return;
    const prev = launchBounceTimers.get(el);
    if (prev) clearTimeout(prev);
    el.classList.remove('is-launching');
    void el.offsetWidth;
    el.classList.add('is-launching');
    const clear = () => {
      el.classList.remove('is-launching');
      launchBounceTimers.delete(el);
    };
    const onEnd = (e) => {
      if (e.target === el || e.target.classList.contains('app-tile-icon')) {
        el.removeEventListener('animationend', onEnd);
        clear();
      }
    };
    el.addEventListener('animationend', onEnd);
    launchBounceTimers.set(el, setTimeout(() => {
      el.removeEventListener('animationend', onEnd);
      clear();
    }, 520));
  }

  function triggerSwatchPop(btn) {
    if (!btn || reducedMotion.matches) return;
    const prev = swatchPopTimers.get(btn);
    if (prev) clearTimeout(prev);
    btn.classList.remove('is-popping');
    void btn.offsetWidth;
    btn.classList.add('is-popping');
    const clear = () => {
      btn.classList.remove('is-popping');
      swatchPopTimers.delete(btn);
    };
    btn.addEventListener('animationend', clear, { once: true });
    swatchPopTimers.set(btn, setTimeout(clear, 420));
  }

  function pulseCards(selector) {
    if (reducedMotion.matches || dockHidden) return;
    document.querySelectorAll(selector).forEach((card) => {
      const prev = cardPulseTimers.get(card);
      if (prev) clearTimeout(prev);
      card.classList.remove('is-pulsing');
      void card.offsetWidth;
      card.classList.add('is-pulsing');
      const clear = () => {
        card.classList.remove('is-pulsing');
        cardPulseTimers.delete(card);
      };
      card.addEventListener('animationend', clear, { once: true });
      cardPulseTimers.set(card, setTimeout(clear, 380));
    });
  }

  function pulseUsageCards() {
    pulseCards('#usage-sheet .usage-card');
  }

  function pulseSysCards() {
    pulseCards('#sys-card-cpu, #sys-card-ram');
  }

  function triggerRefreshSpinOnce(btn = usageRefresh) {
    if (!btn || reducedMotion.matches) return;
    const prev = spinOnceTimers.get(btn);
    if (prev) clearTimeout(prev);
    btn.classList.remove('spin-once');
    void btn.offsetWidth;
    btn.classList.add('spin-once');
    const clear = () => {
      btn.classList.remove('spin-once');
      const t = spinOnceTimers.get(btn);
      if (t) {
        clearTimeout(t);
        spinOnceTimers.delete(btn);
      }
    };
    btn.addEventListener('animationend', clear, { once: true });
    spinOnceTimers.set(btn, setTimeout(clear, 540));
  }

  function animateUsageNumber(elId, val, prefix = '', suffix = '%', forceFromZero = false) {
    const el = document.getElementById(elId);
    if (!el) return;
    const prevRaf = countUpRafs.get(elId);
    if (prevRaf) {
      cancelAnimationFrame(prevRaf);
      countUpRafs.delete(elId);
    }

    if (val === null || val === undefined) {
      lastPctMap.delete(elId);
      usageBarTargets.delete(elId);
      el.textContent = `${prefix}—%`;
      return;
    }

    usageBarTargets.set(elId, { val, prefix, suffix });
    const startVal = forceFromZero ? 0 : lastPctMap.get(elId);
    lastPctMap.set(elId, val);

    if (reducedMotion.matches || dockHidden || startVal === undefined || startVal === val) {
      el.textContent = `${prefix}${val}${suffix}`;
      return;
    }

    const dur = 380;
    const t0 = performance.now();
    const step = (now) => {
      const t = Math.min(1, (now - t0) / dur);
      const eased = 1 - Math.pow(1 - t, 3);
      const cur = Math.round(startVal + (val - startVal) * eased);
      el.textContent = `${prefix}${cur}${suffix}`;
      if (t < 1) {
        countUpRafs.set(elId, requestAnimationFrame(step));
      } else {
        el.textContent = `${prefix}${val}${suffix}`;
        countUpRafs.delete(elId);
      }
    };
    countUpRafs.set(elId, requestAnimationFrame(step));
  }

  function replayUsageCountUp() {
    if (reducedMotion.matches || dockHidden) return;
    ['cdx-5h-pct', 'cdx-wk-pct', 'agy-g5-pct', 'agy-gw-pct', 'agy-35-pct', 'agy-3w-pct'].forEach((id) => {
      const meta = usageBarTargets.get(id);
      if (meta) animateUsageNumber(id, meta.val, meta.prefix, meta.suffix, true);
    });
  }

  // ---------- M3 RIPPLE ----------
  function spawnRipple(el, event) {
    if (!el || reducedMotion.matches) return;
    const stale = el.querySelectorAll('.m3-ripple');
    if (stale.length >= 2) {
      stale[0].remove();
    }
    const r = el.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return;

    const size = Math.max(r.width, r.height);
    const isPointer = event && typeof event.clientX === 'number' && event.clientX > 0;
    const cx = isPointer ? event.clientX - r.left : r.width / 2;
    const cy = isPointer ? event.clientY - r.top : r.height / 2;

    const ripple = document.createElement('span');
    ripple.className = 'm3-ripple';
    ripple.style.width = `${size}px`;
    ripple.style.height = `${size}px`;
    ripple.style.left = `${cx - size / 2}px`;
    ripple.style.top = `${cy - size / 2}px`;
    ripple.setAttribute('aria-hidden', 'true');

    const cleanup = () => ripple.remove();
    ripple.addEventListener('animationend', cleanup, { once: true });
    setTimeout(cleanup, 480);
    el.appendChild(ripple);
  }

  // ---------- POPUP ANIMATION LIFECYCLE (data-state="opening|open|closing") ----------
  function clearPopupLifecycle(el) {
    const t = popupTimers.get(el);
    if (t) {
      clearTimeout(t);
      popupTimers.delete(el);
    }
    const h = popupAnimHandlers.get(el);
    if (h) {
      el.removeEventListener('animationend', h);
      popupAnimHandlers.delete(el);
    }
  }

  function isElOpen(el) {
    return Boolean(el && !el.classList.contains('hidden') && el.dataset.state !== 'closing');
  }

  function openAnimated(el, kind) {
    if (!el) return;
    clearPopupLifecycle(el);
    const wasVisible = !el.classList.contains('hidden');
    el.classList.remove('hidden');

    if (reducedMotion.matches) {
      el.dataset.state = 'open';
      el.classList.add('is-open');
      syncHitRects();
      return;
    }

    if (wasVisible && el.dataset.state) {
      el.dataset.state = '';
      el.classList.remove('is-open');
      void el.offsetWidth;
    }

    el.dataset.state = 'opening';
    el.classList.add('is-open');

    const dur = POPUP_OPEN_MS[kind] ?? 280;
    const finish = () => {
      clearPopupLifecycle(el);
      if (el.dataset.state === 'opening') {
        el.dataset.state = 'open';
        syncHitRects();
      }
    };

    const onAnimEnd = (e) => {
      if (e.target !== el) return;
      finish();
    };

    el.addEventListener('animationend', onAnimEnd);
    popupAnimHandlers.set(el, onAnimEnd);
    popupTimers.set(el, setTimeout(finish, dur + 80));
    scheduleHitRectSync(dur + 80);
  }

  function closeAnimated(el, kind, afterClose) {
    if (!el) {
      afterClose?.();
      return;
    }
    clearPopupLifecycle(el);
    if (el.classList.contains('hidden')) {
      el.dataset.state = '';
      el.classList.remove('is-open');
      afterClose?.();
      return;
    }

    el.dataset.state = 'closing';
    el.classList.remove('is-open');

    if (reducedMotion.matches) {
      el.classList.add('hidden');
      el.dataset.state = '';
      afterClose?.();
      syncHitRects();
      return;
    }

    // Drop hit rect immediately so clicks pass through while closing
    syncHitRects();

    const dur = POPUP_CLOSE_MS[kind] ?? 160;
    const finish = () => {
      clearPopupLifecycle(el);
      if (el.dataset.state === 'closing') {
        el.classList.add('hidden');
        el.dataset.state = '';
        afterClose?.();
        syncHitRects();
      }
    };

    const onAnimEnd = (e) => {
      if (e.target !== el) return;
      finish();
    };

    el.addEventListener('animationend', onAnimEnd);
    popupAnimHandlers.set(el, onAnimEnd);
    popupTimers.set(el, setTimeout(finish, dur + 60));
    scheduleHitRectSync(dur + 60);
  }

  function syncWidgetSlotExpanded() {
    widgetSlot?.classList.toggle('is-expanded', usageExpanded || sysExpanded);
    widgetSlot?.classList.toggle('expanded', usageExpanded || sysExpanded);
  }

  function openUsage() {
    const target = usageSheet || usageMorph;
    if (!target) return;
    if (usageMorph) clearPopupLifecycle(usageMorph);
    if (usageSheet) clearPopupLifecycle(usageSheet);

    if (usageSheet && usageSheetInitiallyHidden) {
      usageSheet.classList.remove('hidden');
    }

    usageExpanded = true;
    usageMorph?.classList.add('expanded');
    syncWidgetSlotExpanded();

    if (reducedMotion.matches) {
      if (usageSheet) usageSheet.dataset.state = 'open';
      syncHitRects();
      return;
    }

    // Keep data-state strictly on #usage-sheet so [data-state] panel keyframes
    // never fade or shift the persistent collapsed #widget-bar-toggle capsule
    if (usageSheet) usageSheet.dataset.state = 'opening';
    pulseUsageCards();
    replayUsageCountUp();

    const dur = POPUP_OPEN_MS.usage;
    const finish = () => {
      if (usageMorph) clearPopupLifecycle(usageMorph);
      if (usageSheet) clearPopupLifecycle(usageSheet);
      if (usageSheet && usageSheet.dataset.state === 'opening') {
        usageSheet.dataset.state = 'open';
        syncHitRects();
      }
    };

    const onAnimEnd = (e) => {
      if (e.target !== target) return;
      finish();
    };
    target.addEventListener('animationend', onAnimEnd);
    popupAnimHandlers.set(target, onAnimEnd);
    popupTimers.set(target, setTimeout(finish, dur + 80));
    scheduleHitRectSync(dur + 80);
  }

  function closeUsage() {
    const target = usageSheet || usageMorph;
    if (!target) return;
    const sheetState = usageSheet?.dataset.state || '';
    const isExpanded = usageExpanded || Boolean(usageMorph?.classList.contains('expanded')) || sheetState === 'opening' || sheetState === 'open';
    if (usageMorph) clearPopupLifecycle(usageMorph);
    if (usageSheet) clearPopupLifecycle(usageSheet);
    if (!isExpanded) {
      if (usageSheet) usageSheet.dataset.state = '';
      usageExpanded = false;
      syncWidgetSlotExpanded();
      return;
    }

    if (reducedMotion.matches) {
      usageExpanded = false;
      usageMorph?.classList.remove('expanded');
      if (usageSheet) {
        usageSheet.dataset.state = '';
        if (usageSheetInitiallyHidden) usageSheet.classList.add('hidden');
      }
      syncWidgetSlotExpanded();
      syncHitRects();
      return;
    }

    if (usageSheet) usageSheet.dataset.state = 'closing';
    // Shrink hit rect immediately back to collapsed capsule
    syncHitRects();

    const dur = POPUP_CLOSE_MS.usage;
    const finish = () => {
      if (usageMorph) clearPopupLifecycle(usageMorph);
      if (usageSheet) clearPopupLifecycle(usageSheet);
      if (!usageSheet || usageSheet.dataset.state === 'closing') {
        usageExpanded = false;
        usageMorph?.classList.remove('expanded');
        if (usageSheet) {
          usageSheet.dataset.state = '';
          if (usageSheetInitiallyHidden) usageSheet.classList.add('hidden');
        }
        syncWidgetSlotExpanded();
        syncHitRects();
      }
    };

    const onAnimEnd = (e) => {
      if (e.target !== target) return;
      finish();
    };
    target.addEventListener('animationend', onAnimEnd);
    popupAnimHandlers.set(target, onAnimEnd);
    popupTimers.set(target, setTimeout(finish, dur + 60));
    scheduleHitRectSync(dur + 60);
  }

  function openSys() {
    const target = sysSheet || sysMorph;
    if (!target) return;
    if (sysMorph) clearPopupLifecycle(sysMorph);
    if (sysSheet) clearPopupLifecycle(sysSheet);

    if (sysSheet && sysSheetInitiallyHidden) {
      sysSheet.classList.remove('hidden');
    }

    sysExpanded = true;
    sysCpuWarmupDone = false;
    clearTimeout(sysCpuWarmupTimer);
    sysMorph?.classList.add('expanded');
    syncWidgetSlotExpanded();

    // Draw sparklines right away from buffered history before fresh detail arrives
    renderSparkline(sysCpuSpark, cpuHistory);
    renderSparkline(sysRamSpark, ramHistory);
    if (sysDetailState) {
      renderSystemDetail(sysDetailState, false);
    }

    clearInterval(sysDetailTimer);
    sysDetailTimer = setInterval(refreshSystemDetail, 1200);
    refreshSystemDetail();

    if (reducedMotion.matches) {
      if (sysSheet) sysSheet.dataset.state = 'open';
      syncHitRects();
      return;
    }

    if (sysSheet) sysSheet.dataset.state = 'opening';
    pulseSysCards();
    replaySysCountUp();

    const dur = POPUP_OPEN_MS.sys;
    const finish = () => {
      if (sysMorph) clearPopupLifecycle(sysMorph);
      if (sysSheet) clearPopupLifecycle(sysSheet);
      if (sysSheet && sysSheet.dataset.state === 'opening') {
        sysSheet.dataset.state = 'open';
        syncHitRects();
      }
    };

    const onAnimEnd = (e) => {
      if (e.target !== target) return;
      finish();
    };
    target.addEventListener('animationend', onAnimEnd);
    popupAnimHandlers.set(target, onAnimEnd);
    popupTimers.set(target, setTimeout(finish, dur + 80));
    scheduleHitRectSync(dur + 80);
  }

  function closeSys() {
    clearInterval(sysDetailTimer);
    sysDetailTimer = null;
    clearTimeout(sysCpuWarmupTimer);
    sysCpuWarmupTimer = null;

    const target = sysSheet || sysMorph;
    if (!target) return;
    const sheetState = sysSheet?.dataset.state || '';
    const isExpanded = sysExpanded || Boolean(sysMorph?.classList.contains('expanded')) || sheetState === 'opening' || sheetState === 'open';
    if (sysMorph) clearPopupLifecycle(sysMorph);
    if (sysSheet) clearPopupLifecycle(sysSheet);
    if (!isExpanded) {
      if (sysSheet) sysSheet.dataset.state = '';
      sysExpanded = false;
      syncWidgetSlotExpanded();
      return;
    }

    if (reducedMotion.matches) {
      sysExpanded = false;
      sysMorph?.classList.remove('expanded');
      if (sysSheet) {
        sysSheet.dataset.state = '';
        if (sysSheetInitiallyHidden) sysSheet.classList.add('hidden');
      }
      syncWidgetSlotExpanded();
      syncHitRects();
      return;
    }

    if (sysSheet) sysSheet.dataset.state = 'closing';
    syncHitRects();

    const dur = POPUP_CLOSE_MS.sys;
    const finish = () => {
      if (sysMorph) clearPopupLifecycle(sysMorph);
      if (sysSheet) clearPopupLifecycle(sysSheet);
      if (!sysSheet || sysSheet.dataset.state === 'closing') {
        sysExpanded = false;
        sysMorph?.classList.remove('expanded');
        if (sysSheet) {
          sysSheet.dataset.state = '';
          if (sysSheetInitiallyHidden) sysSheet.classList.add('hidden');
        }
        syncWidgetSlotExpanded();
        syncHitRects();
      }
    };

    const onAnimEnd = (e) => {
      if (e.target !== target) return;
      finish();
    };
    target.addEventListener('animationend', onAnimEnd);
    popupAnimHandlers.set(target, onAnimEnd);
    popupTimers.set(target, setTimeout(finish, dur + 60));
    scheduleHitRectSync(dur + 60);
  }

  function setDynamicOrigin(menuEl, clientX, clientY, left, top, menuW, menuH) {
    const stageRect = stage.getBoundingClientRect();
    const clickX = clientX - stageRect.left;
    const clickY = clientY - stageRect.top;
    const ox = clickX > left + menuW / 2 ? 'right' : 'left';
    const oy = clickY > top + menuH / 2 ? 'bottom' : 'top';
    menuEl.style.transformOrigin = `${oy} ${ox}`;
  }

  function syncTriggerStates(mode, powerOpen = false) {
    const startActive = mode === 'start' || mode === 'power';
    const trayActive = mode === 'tray';
    const ctrlActive = mode === 'control';
    const calActive = mode === 'calendar';
    const widgetActive = mode === 'usage' || mode === 'sys';

    dockStartBtn?.classList.toggle('is-active', startActive);
    dockStartBtn?.setAttribute('aria-expanded', String(startActive));

    dockTrayBtn?.classList.toggle('is-active', trayActive);
    dockTrayBtn?.setAttribute('aria-expanded', String(trayActive));
    trayChev?.classList.toggle('open', trayActive);

    dockCtrlBtn?.classList.toggle('is-active', ctrlActive);
    dockCtrlBtn?.setAttribute('aria-expanded', String(ctrlActive));

    dockClockBtn?.classList.toggle('is-active', calActive);
    dockClockBtn?.setAttribute('aria-expanded', String(calActive));

    if (widgetBarToggle) {
      widgetBarToggle.classList.toggle('is-active', widgetActive);
      widgetBarToggle.setAttribute('aria-expanded', String(widgetActive));
      widgetBarToggle.setAttribute('aria-controls', activeWidget === 'usage' ? 'usage-sheet' : 'sys-sheet');
    }

    btnStartPower?.classList.toggle('is-active', powerOpen);
    btnStartPower?.setAttribute('aria-expanded', String(powerOpen));
  }

  // ---------- HELPERS ----------
  const TOAST_DURATION_MS = 2200;
  function showToast(msg) {
    if (!toastEl) return;
    toastEl.textContent = localizeBackendMsg(msg);
    toastEl.style.setProperty('--toast-dur', `${TOAST_DURATION_MS}ms`);
    // Restart ::after progress bar cleanly if a toast replaces an active one
    if (!toastEl.classList.contains('hidden')) {
      toastEl.classList.remove('is-timing');
      toastEl.classList.add('hidden');
      void toastEl.offsetWidth;
    }
    toastEl.classList.add('is-timing');
    openAnimated(toastEl, 'toast');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      closeAnimated(toastEl, 'toast', () => {
        toastEl.classList.remove('is-timing');
      });
    }, TOAST_DURATION_MS);
  }

  function iconForApp(entry) {
    if (entry.icon) {
      iconCache.set(entry.path.toLowerCase(), entry.icon);
      if (entry.target) iconCache.set(entry.target.toLowerCase(), entry.icon);
      return entry.icon;
    }
    const keyT = entry.target ? entry.target.toLowerCase() : '';
    const keyP = entry.path ? entry.path.toLowerCase() : '';
    if (keyT && iconCache.has(keyT) && iconCache.get(keyT)) return iconCache.get(keyT);
    if (keyP && iconCache.has(keyP) && iconCache.get(keyP)) return iconCache.get(keyP);
    return null;
  }

  function queueIconFetch(entry) {
    if (!invoke) return;
    const key = entry.path;
    if (!key || iconCache.has(key.toLowerCase())) return;
    iconQueue.add(key);
    if (iconBatchTimer) return;
    iconBatchTimer = setTimeout(async () => {
      const batch = Array.from(iconQueue).slice(0, 36);
      batch.forEach((k) => iconQueue.delete(k));
      iconBatchTimer = null;
      if (!batch.length) return;
      try {
        const res = await invoke('get_icons_batch', { paths: batch });
        let updated = false;
        for (const [path, uri] of Object.entries(res || {})) {
          iconCache.set(path.toLowerCase(), uri || null);
          if (uri) updated = true;
        }
        if (updated && activePopup === 'start') {
          patchVisibleStartIcons();
        }
      } catch (_) {}
      if (iconQueue.size > 0) {
        const next = Array.from(iconQueue)[0];
        queueIconFetch({ path: next });
      }
    }, 35);
  }

  function patchVisibleStartIcons() {
    document.querySelectorAll('[data-icon-path]').forEach((wrap) => {
      const p = wrap.getAttribute('data-icon-path') || '';
      const uri = iconCache.get(p.toLowerCase());
      if (uri && !wrap.querySelector('img')) {
        const img = document.createElement('img');
        img.src = uri;
        img.alt = '';
        wrap.innerHTML = '';
        wrap.appendChild(img);
      }
    });
  }

  function makeFallbackBox(name, cls) {
    const d = document.createElement('div');
    d.className = cls;
    d.textContent = (name || '?').trim().slice(0, 2).toUpperCase();
    return d;
  }

  // ---------- WINDOW <-> APP MATCHING ----------
  function isTrayOnlyWin(w) {
    return Boolean(w && (w.is_tray_only || !w.hwnd));
  }

  function windowMatchesApp(win, app) {
    // Tray-only background processes stay strictly in ^ panel, never as dock dots
    if (isTrayOnlyWin(win)) return false;

    const wExe = (win.exe_name || '').toLowerCase();
    const wPath = (win.exe_path || '').toLowerCase();
    const aExe = (app.exe || '').toLowerCase();
    const aPath = (app.path || '').toLowerCase();
    const aName = (app.name || '').toLowerCase();

    if (aExe && wExe === aExe) return true;
    if (app.target && wPath && app.target.toLowerCase() === wPath) return true;

    // UWP package match (e.g., OpenAI.Codex_2p2nqsd0c76g0!Skydive)
    if (app.is_uwp && aPath.startsWith('shell:appsfolder\\')) {
      const aumid = aPath.slice('shell:appsfolder\\'.length);
      const pkgPrefix = aumid.split('!')[0].split('_')[0];
      if (pkgPrefix && pkgPrefix.length >= 4 && wPath.includes(pkgPrefix)) return true;
      const tail = (aumid.split('!')[1] || '').toLowerCase();
      if (tail && tail.length >= 4 && wExe.includes(tail)) return true;
      if (aName && aName.length >= 4 && (wExe.includes(aName) || (win.title || '').toLowerCase().includes(aName))) {
        return true;
      }
    }
    return false;
  }

  // ---------- POPUP POSITIONING & STATE ----------
  function hideCtxMenus() {
    closeAnimated(ctxMenu, 'ctx');
    closeAnimated(dockCtxMenu, 'ctx');
    closeAnimated(trayCtxMenu, 'ctx');
    closeAnimated(powerPanel, 'power');
    btnStartPower?.classList.remove('is-active');
    btnStartPower?.setAttribute('aria-expanded', 'false');
    ctxTarget = null;
    trayCtxTarget = null;
  }

  function positionPopupAboveEl(popup, anchorEl, widthPx) {
    if (!popup || !anchorEl) return;
    const stageRect = stage.getBoundingClientRect();
    const bRect = anchorEl.getBoundingClientRect();
    const centerX = bRect.left - stageRect.left + bRect.width / 2;
    const leftPx = Math.max(12, Math.min(stageRect.width - widthPx - 12, centerX - widthPx / 2));
    popup.style.left = `${leftPx}px`;
    popup.style.right = 'auto';
  }

  function setMode(mode) {
    if (dragState) cancelAppDrag();
    hideCtxMenus();
    activePopup = mode || null;

    if (activePopup && dockHidden) {
      setDockVisibility(false);
    }

    const showStart = mode === 'start';
    const showTray = mode === 'tray';
    const showUsage = mode === 'usage';
    const showSys = mode === 'sys';
    const showControl = mode === 'control';
    const showCal = mode === 'calendar';
    const showSettings = mode === 'settings';
    const showPower = mode === 'power';
    const showPicker = mode === 'picker';

    syncTriggerStates(activePopup, showPower);

    if (showStart) {
      appSearch.value = '';
      searchClear.classList.add('hidden');
      searchEnterHint?.classList.add('hidden');
      renderStart('');
      openAnimated(startPanel, 'start');
      setTimeout(() => appSearch.focus(), reducedMotion.matches ? 0 : 60);
      if (invoke && Date.now() - lastAppsScanAt > 12000) {
        lastAppsScanAt = Date.now();
        invoke('refresh_installed_apps').then((list) => {
          if (Array.isArray(list)) {
            installedApps = list;
            if (activePopup === 'start') renderStart(appSearch.value);
          }
        }).catch(() => {});
      }
    } else {
      closeAnimated(startPanel, 'start');
    }

    if (showTray) {
      positionPopupAboveEl(trayPanel, dockTrayBtn, 268);
      renderTray(true);
      openAnimated(trayPanel, 'tray');
      refreshWindows();
    } else {
      closeAnimated(trayPanel, 'tray');
    }

    if (showControl) {
      positionPopupAboveEl(controlPanel, dockCtrlBtn, 280);
      renderControlPanel();
      openAnimated(controlPanel, 'control');
      refreshSystem();
      refreshAudioSessions();
      clearInterval(audioPollTimer);
      audioPollTimer = setInterval(refreshAudioSessions, 1500);
    } else {
      clearInterval(audioPollTimer);
      audioPollTimer = null;
      draggingSessionId = null;
      audioRenderDeferred = false;
      closeAnimated(controlPanel, 'control');
    }

    if (showSettings && settingsPanel) {
      openAnimated(settingsPanel, 'settings');
    } else if (settingsPanel) {
      closeAnimated(settingsPanel, 'settings');
    }

    if (showCal) {
      positionPopupAboveEl(calendarPanel, dockClockBtn, 284);
      renderCalendar(0);
      openAnimated(calendarPanel, 'calendar');
    } else {
      closeAnimated(calendarPanel, 'calendar');
    }

    if (showPower) {
      const sRect = stage.getBoundingClientRect();
      const spRect = startPanel.getBoundingClientRect();
      if (isElOpen(startPanel)) {
        powerPanel.style.left = `${Math.min(sRect.width - 224, spRect.right - sRect.left - 212)}px`;
        powerPanel.style.bottom = '132px';
      } else {
        powerPanel.style.left = `${Math.max(12, sRect.width / 2 - 106)}px`;
        powerPanel.style.bottom = '78px';
      }
      powerPanel.style.top = 'auto';
      powerPanel.style.transformOrigin = 'bottom right';
      openAnimated(powerPanel, 'power');
    }

    if (!showPicker) {
      closeAnimated(winPickerPanel, 'picker');
    }

    if (showUsage) {
      openUsage();
      if (invoke) updateUsageCountdowns();
    } else {
      closeUsage();
    }

    if (showSys) {
      openSys();
    } else {
      closeSys();
    }

    syncHitRects();
  }

  // ---------- RENDER DOCK (M3 Expressive, zero wave loop) ----------
  function renderDock() {
    dockAppsList.innerHTML = '';

    // 1. Pinned apps
    const matchedHwnds = new Set();
    for (const app of pinnedDock) {
      const wins = runningWindows.filter((w) => windowMatchesApp(w, app));
      wins.forEach((w) => matchedHwnds.add(w.hwnd));
      const isRunning = wins.length > 0;
      const isActive = wins.some((w) => w.is_foreground);

      const btn = document.createElement('button');
      btn.className = 'dock-icon';
      if (isRunning) btn.classList.add('running');
      if (isActive) btn.classList.add('active');
      btn.title = app.name;
      btn.setAttribute('aria-label', app.name);
      btn.setAttribute('aria-pressed', String(isActive));

      const uri = iconForApp(app) || wins.find((w) => w.icon)?.icon || null;
      if (uri) {
        const img = document.createElement('img');
        img.src = uri;
        img.alt = '';
        btn.appendChild(img);
      } else {
        btn.appendChild(makeFallbackBox(app.name, 'dock-icon-fallback'));
      }

      if (isRunning) {
        const dot = document.createElement('span');
        dot.className = 'dock-dot' + (isActive ? ' active' : '');
        dot.setAttribute('aria-hidden', 'true');
        btn.appendChild(dot);
      }

      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        if (wins.length === 0) {
          triggerLaunchBounce(btn);
          invoke?.('launch_app_cmd', { path: app.path, asAdmin: false }).catch((err) => showToast(String(err)));
        } else if (wins.length === 1) {
          // Backend LAST_EXTERNAL_FG_HWND toggles minimize/restore cleanly
          invoke?.('focus_window_cmd', { hwnd: wins[0].hwnd, allowMinimize: true }).catch(() => {});
          setTimeout(refreshWindows, 120);
        } else {
          openWindowPicker(app.name, wins, btn);
        }
      });

      btn.addEventListener('mousedown', (e) => {
        if (e.button === 1) e.preventDefault();
      });

      btn.addEventListener('auxclick', async (e) => {
        if (e.button !== 1 || wins.length === 0) return;
        e.preventDefault();
        e.stopPropagation();
        const targetWin = wins.find((w) => w.is_foreground) || wins[0];
        await invoke?.('close_window_cmd', { hwnd: targetWin.hwnd }).catch(() => {});
        runningWindows = runningWindows.filter((x) => x.hwnd !== targetWin.hwnd);
        renderDock();
        setTimeout(refreshWindows, 220);
      });

      btn.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        e.stopPropagation();
        openAppContextMenu(e.clientX, e.clientY, app, wins[0]?.hwnd || null);
      });

      dockAppsList.appendChild(btn);
    }

    // 2. Unpinned running windows (grouped by exe_name; tray-only excluded from dock)
    const unpinnedGroups = new Map();
    for (const w of runningWindows) {
      if (isTrayOnlyWin(w)) continue;
      if (matchedHwnds.has(w.hwnd)) continue;
      // GlassQuota helper stays in ^ Background Programs
      if ((w.exe_name || '').toLowerCase() === 'glassquota.exe') continue;
      const key = w.exe_name || `hwnd:${w.hwnd}`;
      if (!unpinnedGroups.has(key)) unpinnedGroups.set(key, []);
      unpinnedGroups.get(key).push(w);
    }

    if (unpinnedGroups.size > 0 && pinnedDock.length > 0) {
      const sep = document.createElement('div');
      sep.className = 'dock-pinned-sep';
      sep.setAttribute('aria-hidden', 'true');
      dockAppsList.appendChild(sep);
    }

    for (const [, wins] of unpinnedGroups) {
      const lead = wins[0];
      const isActive = wins.some((w) => w.is_foreground);
      const fakeEntry = {
        id: `run-${lead.exe_name || lead.hwnd}`,
        name: lead.app_name || lead.title,
        path: lead.exe_path || '',
        target: lead.exe_path || '',
        exe: lead.exe_name || '',
        is_uwp: false,
      };

      const btn = document.createElement('button');
      btn.className = 'dock-icon running' + (isActive ? ' active' : '');
      btn.title = fakeEntry.name;
      btn.setAttribute('aria-label', fakeEntry.name);
      btn.setAttribute('aria-pressed', String(isActive));

      if (lead.icon) {
        const img = document.createElement('img');
        img.src = lead.icon;
        img.alt = '';
        btn.appendChild(img);
      } else {
        btn.appendChild(makeFallbackBox(fakeEntry.name, 'dock-icon-fallback'));
      }

      const dot = document.createElement('span');
      dot.className = 'dock-dot' + (isActive ? ' active' : '');
      dot.setAttribute('aria-hidden', 'true');
      btn.appendChild(dot);

      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        if (wins.length === 1) {
          invoke?.('focus_window_cmd', { hwnd: lead.hwnd, allowMinimize: true }).catch(() => {});
          setTimeout(refreshWindows, 120);
        } else {
          openWindowPicker(fakeEntry.name, wins, btn);
        }
      });

      btn.addEventListener('mousedown', (e) => {
        if (e.button === 1) e.preventDefault();
      });

      btn.addEventListener('auxclick', async (e) => {
        if (e.button !== 1) return;
        e.preventDefault();
        e.stopPropagation();
        const targetWin = wins.find((w) => w.is_foreground) || lead;
        await invoke?.('close_window_cmd', { hwnd: targetWin.hwnd }).catch(() => {});
        runningWindows = runningWindows.filter((x) => x.hwnd !== targetWin.hwnd);
        renderDock();
        setTimeout(refreshWindows, 220);
      });

      btn.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        e.stopPropagation();
        openAppContextMenu(e.clientX, e.clientY, fakeEntry, lead.hwnd);
      });

      dockAppsList.appendChild(btn);
    }

    syncHitRects();
  }

  function makeWindowRow(w, idx, animate, onClickFocus, onClose, onContextMenu) {
    const row = document.createElement('div');
    row.className = 'tray-row' + (animate && !reducedMotion.matches ? ' row-reveal' : '');
    row.setAttribute('role', 'button');
    row.setAttribute('tabindex', '0');
    row.setAttribute('aria-label', w.title || w.app_name || t('common.window'));
    if (animate && !reducedMotion.matches) {
      row.style.animationDelay = `${30 + Math.min(idx * 22, 220)}ms`;
    }

    const left = document.createElement('div');
    left.className = 'tray-row-left';

    const icoWrap = document.createElement('div');
    icoWrap.className = 'tray-row-icon';
    if (w.icon) {
      const img = document.createElement('img');
      img.src = w.icon;
      img.alt = '';
      icoWrap.appendChild(img);
    } else {
      icoWrap.appendChild(makeFallbackBox(w.app_name || w.title, 'tray-row-fallback'));
    }

    const span = document.createElement('span');
    span.className = 'tray-row-title';
    span.textContent = onClickFocus.useTitle ? (w.title || w.app_name) : (w.app_name || w.title);
    span.title = w.title || w.app_name;

    left.appendChild(icoWrap);
    left.appendChild(span);

    const closeBtn = document.createElement('button');
    closeBtn.className = 'tray-close-btn';
    closeBtn.type = 'button';
    closeBtn.title = t('common.close');
    closeBtn.setAttribute('aria-label', t('common.closeItem', { name: w.app_name || w.title || t('common.window') }));
    closeBtn.textContent = '×';
    closeBtn.addEventListener('click', onClose);

    row.appendChild(left);
    row.appendChild(closeBtn);
    row.addEventListener('click', onClickFocus.handler);
    row.addEventListener('keydown', (e) => {
      if (e.target !== row) return;
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        onClickFocus.handler(e);
      }
    });
    row.addEventListener('contextmenu', onContextMenu);
    return row;
  }

  function openWindowPicker(title, wins, anchorEl) {
    hideCtxMenus();
    closeAnimated(startPanel, 'start');
    closeAnimated(trayPanel, 'tray');
    clearInterval(audioPollTimer);
    audioPollTimer = null;
    draggingSessionId = null;
    audioRenderDeferred = false;
    closeAnimated(controlPanel, 'control');
    closeAnimated(calendarPanel, 'calendar');
    if (settingsPanel) closeAnimated(settingsPanel, 'settings');
    closeUsage();
    closeSys();

    activePopup = 'picker';
    syncTriggerStates(activePopup, false);

    winPickerTitle.textContent = title;
    winPickerCount.textContent = String(wins.length);
    winPickerList.innerHTML = '';

    wins.forEach((w, idx) => {
      const row = makeWindowRow(
        w,
        idx,
        true,
        {
          useTitle: true,
          handler: () => {
            invoke?.('focus_window_cmd', { hwnd: w.hwnd, allowMinimize: false }).catch(() => {});
            setMode(null);
          },
        },
        (e) => {
          e.stopPropagation();
          invoke?.('close_window_cmd', { hwnd: w.hwnd }).catch(() => {});
          setTimeout(refreshWindows, 140);
          setMode(null);
        },
        (e) => {
          e.preventDefault();
          e.stopPropagation();
          const entry = {
            id: `run-${w.exe_name || w.hwnd}`,
            name: w.app_name || w.title,
            path: w.exe_path || '',
            target: w.exe_path || '',
            exe: w.exe_name || '',
            is_uwp: false,
          };
          openAppContextMenu(e.clientX, e.clientY, entry, w.hwnd);
        }
      );
      winPickerList.appendChild(row);
    });

    positionPopupAboveEl(winPickerPanel, anchorEl, 268);
    openAnimated(winPickerPanel, 'picker');
  }

  // ---------- CUSTOM POINTER DRAG-AND-DROP FROM START MENU ----------
  function isPointInEl(x, y, el) {
    if (!el || el.classList.contains('hidden')) return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
  }

  function isAlreadyPinnedStart(entry) {
    const p = (entry?.path || '').toLowerCase();
    if (!p) return false;
    return pinnedStart.some((e) => (e.path || '').toLowerCase() === p);
  }

  function positionDragGhost(x, y, forceZeroTilt = false) {
    if (!dragGhost) return;
    // Clamp icon center directly; CSS margin offsets center onto cursor with 0px shift on scale
    const cx = Math.max(40, Math.min(window.innerWidth - 40, x));
    const cy = Math.max(40, Math.min(window.innerHeight - 40, y));

    let tilt = 0;
    if (dragState && !reducedMotion.matches) {
      if (forceZeroTilt) {
        dragState.tilt = 0;
        dragState.lastX = x;
      } else {
        const prevX = typeof dragState.lastX === 'number' ? dragState.lastX : x;
        const dx = x - prevX;
        dragState.lastX = x;
        const rawTilt = Math.max(-12, Math.min(12, dx * 0.55));
        tilt = (dragState.tilt || 0) * 0.45 + rawTilt * 0.55;
        dragState.tilt = tilt;

        clearTimeout(dragTiltTimer);
        dragTiltTimer = setTimeout(() => {
          if (dragState?.active) {
            positionDragGhost(dragState.curX ?? x, dragState.curY ?? y, true);
          }
        }, 75);
      }
      dragState.curX = x;
      dragState.curY = y;
    }

    dragGhost.style.translate = `${Math.round(cx)}px ${Math.round(cy)}px`;
    dragGhost.style.rotate = `${tilt.toFixed(2)}deg`;
  }

  function updateDragTarget(x, y) {
    if (!dragState || !dragState.active) return;
    const canPin = !dragState.isPinned && !isAlreadyPinnedStart(dragState.entry) && Boolean(dragState.entry.path);
    const overFav = canPin && (isPointInEl(x, y, startDropZone) || isPointInEl(x, y, startPinnedBlock));

    startDropZone?.classList.toggle('is-over', overFav);
    startPinnedBlock?.classList.toggle('is-drop-target', overFav);
    dragGhost?.classList.toggle('is-fav', overFav);

    if (startDropZoneLbl) {
      startDropZoneLbl.textContent = t(overFav ? 'drag.dropToAdd' : 'drag.fav');
    }
  }

  function beginAppDrag(x, y) {
    if (!dragState) return;
    dragState.active = true;
    dragState.lastX = x;
    dragState.curX = x;
    dragState.curY = y;
    dragState.tilt = 0;
    const { entry, isPinned } = dragState;
    const canPin = !isPinned && !isAlreadyPinnedStart(entry) && Boolean(entry.path);

    document.body.classList.add('is-dragging-app');
    if (canPin) {
      startDropZone?.classList.remove('hidden');
    } else {
      startDropZone?.classList.add('hidden');
    }

    if (dragGhostIcon) {
      dragGhostIcon.innerHTML = '';
      const uri = iconForApp(entry);
      if (uri) {
        const img = document.createElement('img');
        img.src = uri;
        img.alt = '';
        dragGhostIcon.appendChild(img);
      } else {
        dragGhostIcon.appendChild(makeFallbackBox(entry.name, 'app-tile-fallback'));
      }
    }
    dragGhost?.classList.remove('hidden');

    positionDragGhost(x, y, true);
    updateDragTarget(x, y);
    syncHitRects();
  }

  function cancelAppDrag() {
    const wasActive = Boolean(dragState && dragState.active);
    clearTimeout(dragTiltTimer);
    dragState = null;
    document.body.classList.remove('is-dragging-app');
    startDropZone?.classList.add('hidden');
    startDropZone?.classList.remove('is-over');
    startPinnedBlock?.classList.remove('is-drop-target');
    if (dragGhost) {
      dragGhost.classList.add('hidden');
      dragGhost.classList.remove('is-fav');
      dragGhost.style.translate = '';
      dragGhost.style.rotate = '';
    }
    if (wasActive) {
      syncHitRects();
    }
  }

  // ---------- RENDER START MENU (v0.5: dense 8-col grid, no alphabet headers) ----------
  function makeAppTile(entry, isPinned = false) {
    const btn = document.createElement('button');
    btn.className = 'app-tile';
    btn.type = 'button';
    btn.draggable = false;
    btn.title = entry.name;

    const icoWrap = document.createElement('div');
    icoWrap.className = 'app-tile-icon';
    icoWrap.setAttribute('data-icon-path', entry.path || '');

    const uri = iconForApp(entry);
    if (uri) {
      const img = document.createElement('img');
      img.src = uri;
      img.alt = '';
      img.draggable = false;
      icoWrap.appendChild(img);
    } else {
      icoWrap.appendChild(makeFallbackBox(entry.name, 'app-tile-fallback'));
      queueIconFetch(entry);
    }

    const label = document.createElement('span');
    label.className = 'app-tile-name';
    label.textContent = entry.name;

    btn.appendChild(icoWrap);
    btn.appendChild(label);

    btn.addEventListener('pointerdown', (e) => {
      if (e.button !== 0) return;
      dragState = {
        entry,
        isPinned,
        startX: e.clientX,
        startY: e.clientY,
        active: false,
        pointerId: e.pointerId,
      };
    });

    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      if (justDragged) {
        e.preventDefault();
        return;
      }
      triggerLaunchBounce(btn);
      const closeDelay = reducedMotion.matches ? 0 : 140;
      invoke?.('launch_app_cmd', { path: entry.path, asAdmin: false })
        .then(() => {
          setTimeout(() => {
            if (activePopup === 'start') setMode(null);
          }, closeDelay);
        })
        .catch((err) => showToast(String(err)));
    });

    btn.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      e.stopPropagation();
      openAppContextMenu(e.clientX, e.clientY, entry, null);
    });

    return btn;
  }

  function nameSortRank(name) {
    const first = Array.from(String(name || '').trim())[0] || '';
    const upper = first.toLocaleUpperCase('ru-RU');
    if (/^[A-Z]$/.test(upper)) return 0;
    if (/^[А-ЯЁ]$/.test(upper)) return 1;
    return 2;
  }

  function renderStart(filter = '') {
    const q = filter.trim().toLowerCase();
    startGridTop.innerHTML = '';
    startGridRest.innerHTML = '';

    const topSet = new Set(pinnedStart.map((a) => a.path.toLowerCase()));
    const filteredTop = pinnedStart.filter((a) => !q || a.name.toLowerCase().includes(q));
    const filteredRest = installedApps
      .filter((a) => !topSet.has(a.path.toLowerCase()) && (!q || a.name.toLowerCase().includes(q)))
      .slice()
      .sort((a, b) => {
        const ra = nameSortRank(a.name);
        const rb = nameSortRank(b.name);
        if (ra !== rb) return ra - rb;
        return ruCollator.compare(a.name || '', b.name || '');
      });

    filteredTop.forEach((a) => startGridTop.appendChild(makeAppTile(a, true)));
    filteredRest.forEach((a) => startGridRest.appendChild(makeAppTile(a, false)));

    if (startPinnedCount) startPinnedCount.textContent = String(filteredTop.length);

    startGridTop.classList.toggle('hidden', filteredTop.length === 0);
    startRestLabel.classList.toggle('hidden', filteredRest.length === 0);
    startGridRest.classList.toggle('hidden', filteredRest.length === 0);
    startEmpty.classList.toggle('hidden', filteredTop.length + filteredRest.length > 0);
    syncHitRects();
  }

  // ---------- CONTEXT MENUS ----------
  function openTrayContextMenu(clientX, clientY, winObj) {
    closeAnimated(ctxMenu, 'ctx');
    closeAnimated(dockCtxMenu, 'ctx');
    closeAnimated(powerPanel, 'power');
    btnStartPower?.classList.remove('is-active');
    btnStartPower?.setAttribute('aria-expanded', 'false');

    trayCtxTarget = winObj;
    trayCtxTitle.textContent = winObj.app_name || winObj.title || t('common.app');
    const revealBtn = document.getElementById('tray-ctx-reveal');
    if (revealBtn) revealBtn.classList.toggle('hidden', !winObj.exe_path);

    trayCtxMenu.classList.remove('hidden');
    const stageRect = stage.getBoundingClientRect();
    const menuW = 212;
    const menuH = trayCtxMenu.offsetHeight || 140;
    let left = clientX - stageRect.left;
    let top = clientY - stageRect.top;
    if (left + menuW > stageRect.width - 12) left = stageRect.width - menuW - 12;
    if (top + menuH > stageRect.height - 16) top = stageRect.height - menuH - 16;
    if (left < 12) left = 12;
    if (top < 12) top = 12;
    trayCtxMenu.style.width = `${menuW}px`;
    trayCtxMenu.style.left = `${left}px`;
    trayCtxMenu.style.top = `${top}px`;
    setDynamicOrigin(trayCtxMenu, clientX, clientY, left, top, menuW, menuH);

    openAnimated(trayCtxMenu, 'ctx');
  }

  trayCtxMenu.querySelectorAll('.ctx-item').forEach((btn) => {
    btn.addEventListener('click', async (e) => {
      e.stopPropagation();
      const action = btn.getAttribute('data-tray-action');
      const winObj = trayCtxTarget;
      hideCtxMenus();
      if (!winObj || !invoke) return;

      if (action === 'open') {
        if (isTrayOnlyWin(winObj)) {
          if (winObj.exe_path) {
            await invoke('launch_app_cmd', { path: winObj.exe_path, asAdmin: false })
              .catch((err) => showToast(String(err)));
          }
        } else {
          await invoke('focus_window_cmd', { hwnd: winObj.hwnd, allowMinimize: false }).catch(() => {});
        }
        setMode(null);
      } else if (action === 'reveal') {
        await invoke('reveal_app_cmd', { path: winObj.exe_path || '', target: winObj.exe_path || '' })
          .catch((err) => showToast(String(err)));
      } else if (action === 'close') {
        try {
          if (isTrayOnlyWin(winObj)) {
            await invoke('close_process_cmd', { pid: winObj.pid });
            runningWindows = runningWindows.filter((x) => !(isTrayOnlyWin(x) && x.pid === winObj.pid));
          } else {
            await invoke('close_window_cmd', { hwnd: winObj.hwnd });
            runningWindows = runningWindows.filter((x) => x.hwnd !== winObj.hwnd);
          }
          renderTray(false);
          renderDock();
          showToast(t('ctx.closed', { name: winObj.app_name || winObj.title }));
          setTimeout(refreshWindows, 220);
        } catch (err) {
          showToast(String(err) || t('ctx.closeFailed'));
        }
      }
      syncHitRects();
    });
  });

  function openAppContextMenu(clientX, clientY, entry, hwnd) {
    closeAnimated(dockCtxMenu, 'ctx');
    closeAnimated(trayCtxMenu, 'ctx');
    closeAnimated(powerPanel, 'power');
    btnStartPower?.classList.remove('is-active');
    btnStartPower?.setAttribute('aria-expanded', 'false');

    ctxTarget = { entry, hwnd };
    ctxTitle.textContent = entry.name;

    const isPinnedDock = pinnedDock.some((e) => e.path.toLowerCase() === (entry.path || '').toLowerCase());
    const isPinnedStart = pinnedStart.some((e) => e.path.toLowerCase() === (entry.path || '').toLowerCase());

    ctxPinDock.textContent = t(isPinnedDock ? 'ctx.unpinDock' : 'ctx.pinDock');
    ctxPinStart.textContent = t(isPinnedStart ? 'ctx.unpinStart' : 'ctx.pinStart');
    ctxPinDock.classList.toggle('hidden', !entry.path);
    ctxPinStart.classList.toggle('hidden', !entry.path);
    ctxCloseWin.classList.toggle('hidden', !hwnd);

    ctxMenu.classList.remove('hidden');
    const stageRect = stage.getBoundingClientRect();
    const menuW = 248;
    const menuH = ctxMenu.offsetHeight || 250;
    let left = clientX - stageRect.left;
    let top = clientY - stageRect.top;
    if (left + menuW > stageRect.width - 12) left = stageRect.width - menuW - 12;
    if (top + menuH > stageRect.height - 16) top = stageRect.height - menuH - 16;
    if (left < 12) left = 12;
    if (top < 12) top = 12;
    ctxMenu.style.left = `${left}px`;
    ctxMenu.style.top = `${top}px`;
    setDynamicOrigin(ctxMenu, clientX, clientY, left, top, menuW, menuH);

    openAnimated(ctxMenu, 'ctx');
  }

  ctxMenu.querySelectorAll('.ctx-item').forEach((btn) => {
    btn.addEventListener('click', async (e) => {
      e.stopPropagation();
      const action = btn.getAttribute('data-action');
      const target = ctxTarget;
      hideCtxMenus();
      if (!target || !invoke) return;
      const { entry, hwnd } = target;

      try {
        if (action === 'open') {
          await invoke('launch_app_cmd', { path: entry.path, asAdmin: false });
          setMode(null);
        } else if (action === 'admin') {
          await invoke('launch_app_cmd', { path: entry.path, asAdmin: true });
          showToast(t('ctx.adminToast', { name: entry.name }));
          setMode(null);
        } else if (action === 'reveal') {
          await invoke('reveal_app_cmd', { path: entry.path || '', target: entry.target || '' });
        } else if (action === 'pin-dock') {
          pinnedDock = await invoke('toggle_pin_dock', { entry });
          renderDock();
          showToast(t('ctx.dockUpdated', { name: entry.name }));
        } else if (action === 'pin-start') {
          pinnedStart = await invoke('toggle_pin_start', { entry });
          if (activePopup === 'start') renderStart(appSearch.value);
          showToast(t('ctx.menuUpdated', { name: entry.name }));
        } else if (action === 'close-win' && hwnd) {
          await invoke('close_window_cmd', { hwnd });
          setTimeout(refreshWindows, 140);
        } else if (action === 'uninstall') {
          const res = await invoke('uninstall_app_cmd', {
            name: entry.name || '',
            path: entry.path || '',
            target: entry.target || '',
          });
          showToast(res?.message || t('ctx.uninstallerStarted'));
          setMode(null);
        }
      } catch (err) {
        showToast(String(err));
      }
      syncHitRects();
    });
  });

  // Dock background context menu
  dockContent.addEventListener('contextmenu', (e) => {
    if (e.target.closest('.dock-icon')) return;
    e.preventDefault();
    e.stopPropagation();
    closeAnimated(ctxMenu, 'ctx');
    closeAnimated(trayCtxMenu, 'ctx');

    dockCtxMenu.classList.remove('hidden');
    const stageRect = stage.getBoundingClientRect();
    const menuW = 236;
    const menuH = dockCtxMenu.offsetHeight || 168;
    const left = Math.max(12, Math.min(stageRect.width - menuW - 12, e.clientX - stageRect.left - 20));
    const top = Math.max(12, e.clientY - stageRect.top - menuH - 12);
    dockCtxMenu.style.left = `${left}px`;
    dockCtxMenu.style.top = `${top}px`;
    setDynamicOrigin(dockCtxMenu, e.clientX, e.clientY, left, top, menuW, menuH);

    openAnimated(dockCtxMenu, 'ctx');
  });

  dockCtxMenu.querySelectorAll('.ctx-item').forEach((btn) => {
    btn.addEventListener('click', async (e) => {
      e.stopPropagation();
      const action = btn.getAttribute('data-dock-action');
      hideCtxMenus();
      if (action === 'toggle-size') {
        await toggleSizeMode();
        return;
      }
      if (action === 'cycle-dock-mode') {
        await cycleDockMode();
        return;
      }
      if (action === 'open-settings') {
        setMode(activePopup === 'settings' ? null : 'settings');
        return;
      }
      if (!invoke) return;
      if (action === 'refresh-win') {
        await refreshWindows();
        showToast(t('ctx.windowsRefreshed'));
      } else if (action === 'refresh-apps') {
        installedApps = await invoke('refresh_installed_apps');
        if (activePopup === 'start') renderStart(appSearch.value);
        showToast(t('ctx.appsFound', { count: installedApps.length }));
      } else if (action === 'refresh-usage') {
        doUsageRefresh();
      } else if (action === 'quit') {
        invoke('quit_app');
      }
    });
  });

  // ---------- RENDER BACKGROUND PROGRAMS (^): FULL LIST, ZERO SCROLLBAR ----------
  function renderTray(animate = false) {
    trayList.innerHTML = '';
    const items = runningWindows;
    trayCount.textContent = String(items.length);

    if (items.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'tray-empty';
      empty.textContent = t('tray.empty');
      trayList.appendChild(empty);
      syncHitRects();
      return;
    }

    items.forEach((w, idx) => {
      const trayOnly = isTrayOnlyWin(w);
      const row = makeWindowRow(
        w,
        idx,
        animate,
        {
          useTitle: false,
          handler: () => {
            if (trayOnly) {
              if (w.exe_path) {
                invoke?.('launch_app_cmd', { path: w.exe_path, asAdmin: false })
                  .catch((err) => showToast(String(err)));
              }
            } else {
              invoke?.('focus_window_cmd', { hwnd: w.hwnd, allowMinimize: false }).catch(() => {});
            }
            setMode(null);
          },
        },
        async (e) => {
          e.stopPropagation();
          if (!invoke) return;
          try {
            if (trayOnly) {
              await invoke('close_process_cmd', { pid: w.pid });
              runningWindows = runningWindows.filter((x) => !(isTrayOnlyWin(x) && x.pid === w.pid));
            } else {
              await invoke('close_window_cmd', { hwnd: w.hwnd });
              runningWindows = runningWindows.filter((x) => x.hwnd !== w.hwnd);
            }
            renderTray(false);
            renderDock();
            showToast(t('ctx.closed', { name: w.app_name || w.title }));
            setTimeout(refreshWindows, 220);
          } catch (err) {
            showToast(String(err) || t('ctx.closeFailed'));
          }
        },
        (e) => {
          e.preventDefault();
          e.stopPropagation();
          openTrayContextMenu(e.clientX, e.clientY, w);
        }
      );
      if (trayOnly) row.classList.add('is-tray-only');
      trayList.appendChild(row);
    });

    syncHitRects();
  }

  // ---------- SYSTEM / TRAY / CONTROL / CALENDAR ----------
  function formatUptime(sec) {
    const s = Math.max(0, Math.floor(sec || 0));
    const days = Math.floor(s / 86400);
    const hrs = Math.floor((s % 86400) / 3600);
    const mins = Math.floor((s % 3600) / 60);
    if (days > 0) return t('sys.uptimeDays', { d: days, h: hrs });
    return t('sys.uptimeHrs', { h: hrs, m: mins });
  }

  function syncVolumeSliderVar(val) {
    if (!ctrlVolSlider) return;
    const clamped = Math.max(0, Math.min(100, Math.round(Number(val) || 0)));
    ctrlVolSlider.style.setProperty('--vol-pct', `${clamped}%`);
  }

  function nudgeVolumeIcon() {
    if (!trayVolIco || reducedMotion.matches) return;
    trayVolIco.classList.remove('is-nudging');
    void trayVolIco.offsetWidth;
    trayVolIco.classList.add('is-nudging');
    clearTimeout(volNudgeTimer);
    volNudgeTimer = setTimeout(() => {
      trayVolIco.classList.remove('is-nudging');
    }, 180);
  }

  function sysToneClass(pct, warnAt, errAt) {
    if (pct >= errAt) return 'tone-error';
    if (pct >= warnAt) return 'tone-warning';
    return '';
  }

  function pushHistory(arr, val) {
    const clamped = Math.max(0, Math.min(100, Number(val) || 0));
    arr.push(clamped);
    while (arr.length > SPARK_MAX) arr.shift();
  }

  function renderSparkline(svgEl, values) {
    if (!svgEl) return;
    const area = svgEl.querySelector('.spark-area');
    const line = svgEl.querySelector('.spark-line');
    if (!area || !line) return;
    if (!values || values.length === 0) {
      area.setAttribute('d', '');
      line.setAttribute('d', '');
      return;
    }
    const pts = values.length === 1 ? [values[0], values[0]] : values;
    const w = 280;
    const bottom = 40;
    const usableH = 36;
    let dLine = '';
    for (let i = 0; i < pts.length; i++) {
      const x = (i / (pts.length - 1)) * w;
      const y = bottom - (Math.max(0, Math.min(100, pts[i])) / 100) * usableH;
      dLine += (i === 0 ? 'M ' : ' L ') + x.toFixed(1) + ' ' + y.toFixed(1);
    }
    line.setAttribute('d', dLine);
    area.setAttribute('d', `${dLine} L ${w} 42 L 0 42 Z`);
  }

  function fmtRate(kbps) {
    const v = Math.max(0, Number(kbps) || 0);
    if (v >= 1024) return `${(v / 1024).toFixed(1)} ${t('common.mbps')}`;
    if (v >= 10 || v === 0) return `${Math.round(v)} ${t('common.kbps')}`;
    return `${v.toFixed(1)} ${t('common.kbps')}`;
  }

  function applySysBar(barId, trackId, pctVal, seriesCls, warnAt, errAt, isMini) {
    const clamped = Math.max(0, Math.min(100, Math.round(Number(pctVal) || 0)));
    const ratio = (clamped / 100).toFixed(4);
    const toneCls = sysToneClass(clamped, warnAt, errAt);
    const isFull = clamped >= 99;
    const isEmpty = clamped <= 0;

    const bar = document.getElementById(barId);
    const track = document.getElementById(trackId) || bar?.parentElement || null;
    if (bar) {
      bar.style.setProperty('--p', ratio);
      const delayCls = bar.className.match(/bar-d\d/)?.[0] || '';
      const cls = isMini ? ['mini-fill', 'm3-fill'] : ['bar-fill', 'm3-fill'];
      if (delayCls) cls.push(delayCls);
      cls.push(seriesCls);
      if (toneCls) cls.push(toneCls);
      if (isFull) cls.push('is-full');
      if (isEmpty) cls.push('is-empty');
      bar.className = cls.join(' ');
    }
    if (track) {
      track.style.setProperty('--p', ratio);
      track.classList.remove('series-cdx', 'series-agy', 'series-3p', 'tone-warning', 'tone-error');
      track.classList.add(seriesCls);
      if (toneCls) track.classList.add(toneCls);
      track.classList.toggle('is-full', isFull);
      track.classList.toggle('is-empty', isEmpty);
    }
    return { clamped, toneCls };
  }

  function replaySysCountUp() {
    if (reducedMotion.matches || dockHidden) return;
    ['sys-cpu-pct', 'sys-ram-pct', 'sys-disk-pct'].forEach((id) => {
      const meta = usageBarTargets.get(id);
      if (meta) animateUsageNumber(id, meta.val, meta.prefix, meta.suffix, true);
    });
  }

  function renderSystem() {
    const cpu = Math.max(0, Math.min(100, Math.round(Number(systemState.cpu_percent) || 0)));
    const ram = Math.max(0, Math.min(100, Math.round(Number(systemState.ram_percent) || 0)));

    dockLangBtn.textContent = systemState.lang_label || (currentLang === 'en' ? 'EN' : 'RU');
    statCpu.textContent = `${cpu}%`;
    statRam.textContent = `${ram}%`;
    statUptime.textContent = formatUptime(systemState.uptime_seconds);

    // Collapsed Sistema mini bar
    if (sysMiniCpu) animateUsageNumber('sys-mini-cpu', cpu);
    if (sysMiniRam) animateUsageNumber('sys-mini-ram', ram);
    const cInfo = applySysBar('sys-mini-cpu-bar', 'sys-mini-cpu-track', cpu, 'series-cdx', 75, 90, true);
    const rInfo = applySysBar('sys-mini-ram-bar', 'sys-mini-ram-track', ram, 'series-agy', 80, 92, true);
    if (sysMiniDotCpu) sysMiniDotCpu.className = ['mini-dot', 'series-cdx', cInfo.toneCls].filter(Boolean).join(' ');
    if (sysMiniDotRam) sysMiniDotRam.className = ['mini-dot', 'series-agy', rInfo.toneCls].filter(Boolean).join(' ');

    if (systemState.net_type === 'ethernet') {
      trayNetIco.innerHTML = SVG_ETH;
    } else if (systemState.net_type === 'offline') {
      trayNetIco.innerHTML = SVG_OFFLINE;
    } else {
      trayNetIco.innerHTML = SVG_WIFI;
    }

    if (systemState.muted || systemState.volume_percent === 0) {
      trayVolIco.innerHTML = SVG_VOL_MUTE;
    } else if (systemState.volume_percent < 45) {
      trayVolIco.innerHTML = SVG_VOL_LOW;
    } else {
      trayVolIco.innerHTML = SVG_VOL_ON;
    }

    if (activePopup === 'control') {
      renderControlPanel();
    }
  }

  function formatCpu(val) {
    const v = Math.max(0, Number(val) || 0);
    return v < 10 ? v.toFixed(1) : String(Math.round(v));
  }

  function setSysSortMode(mode) {
    const next = mode === 'cpu' ? 'cpu' : 'ram';
    const changed = next !== sysSortMode;
    sysSortMode = next;

    sysCardCpu?.classList.toggle('active', sysSortMode === 'cpu');
    sysCardCpu?.classList.toggle('is-selected', sysSortMode === 'cpu');
    sysCardCpu?.setAttribute('aria-pressed', String(sysSortMode === 'cpu'));
    sysCardRam?.classList.toggle('active', sysSortMode === 'ram');
    sysCardRam?.classList.toggle('is-selected', sysSortMode === 'ram');
    sysCardRam?.setAttribute('aria-pressed', String(sysSortMode === 'ram'));
    if (sysTopTitle) {
      sysTopTitle.textContent = t(sysSortMode === 'cpu' ? 'sys.topCpu' : 'sys.topRam');
    }
    if (sysDetailState) {
      renderSysTopProcs(sysDetailState, changed);
    }
  }

  function renderSysTopProcs(d, animateSwap = false) {
    if (!sysTopProcs || !d) return;
    sysTopProcs.innerHTML = '';

    const isCpu = sysSortMode === 'cpu';
    const rawList = isCpu ? d.top_cpu_processes : d.top_processes;
    const procs = Array.isArray(rawList) ? rawList.slice(0, 5) : [];
    if (procs.length === 0) {
      const empty = document.createElement('div');
      empty.className = 'sys-mini-sub';
      empty.textContent = t('common.noData');
      sysTopProcs.appendChild(empty);
      return;
    }

    if (isCpu) {
      const maxCpu = Math.max(0, ...procs.map((p) => Number(p.cpu_percent) || 0));
      const scaleMax = maxCpu > 70 ? 100 : Math.max(maxCpu, 10);
      procs.forEach((p) => {
        const cpuPct = Math.max(0, Number(p.cpu_percent) || 0);
        const ramMb = Math.round(Number(p.ram_mb) || 0);
        const ratio = Math.max(0.03, Math.min(1, cpuPct / scaleMax));
        const row = document.createElement('div');
        row.className = 'sys-proc-row is-cpu';
        row.style.setProperty('--p', ratio.toFixed(4));
        row.title = `${ramMb} ${t('common.mb')}`;

        const nameSpan = document.createElement('span');
        nameSpan.className = 'sys-proc-name';
        nameSpan.textContent = localizeProcessName(p.name);

        const valSpan = document.createElement('span');
        valSpan.className = 'sys-proc-mem tabular';
        valSpan.textContent = `${formatCpu(cpuPct)}%`;

        row.appendChild(nameSpan);
        row.appendChild(valSpan);
        sysTopProcs.appendChild(row);
      });
    } else {
      const maxRam = Math.max(1, ...procs.map((p) => Number(p.ram_mb) || 0));
      procs.forEach((p) => {
        const ramMb = Number(p.ram_mb) || 0;
        const ratio = Math.max(0.03, Math.min(1, ramMb / maxRam));
        const localizedName = localizeProcessName(p.name);
        const row = document.createElement('div');
        row.className = 'sys-proc-row';
        row.style.setProperty('--p', ratio.toFixed(4));
        row.title = localizedName;

        const nameSpan = document.createElement('span');
        nameSpan.className = 'sys-proc-name';
        nameSpan.textContent = localizedName;

        const memSpan = document.createElement('span');
        memSpan.className = 'sys-proc-mem tabular';
        memSpan.textContent = ramMb >= 1024
          ? `${(ramMb / 1024).toFixed(2)} ${t('common.gb')}`
          : `${Math.round(ramMb)} ${t('common.mb')}`;

        row.appendChild(nameSpan);
        row.appendChild(memSpan);
        sysTopProcs.appendChild(row);
      });
    }

    if (animateSwap && !reducedMotion.matches) {
      sysTopProcs.classList.remove('is-switching');
      void sysTopProcs.offsetWidth;
      sysTopProcs.classList.add('is-switching');
      clearTimeout(sysProcFadeTimer);
      sysProcFadeTimer = setTimeout(() => {
        sysTopProcs.classList.remove('is-switching');
      }, 220);
    }
  }

  function renderSystemDetail(d, recordHistory = true) {
    if (!d) return;
    sysDetailState = d;

    const cpu = Math.max(0, Math.min(100, Math.round(Number(d.cpu_percent) || 0)));
    const ram = Math.max(0, Math.min(100, Math.round(Number(d.ram_percent) || 0)));
    const disk = Math.max(0, Math.min(100, Math.round(Number(d.disk_percent) || 0)));

    if (recordHistory) {
      pushHistory(cpuHistory, cpu);
      pushHistory(ramHistory, ram);
    }

    if (sysCpuCores) sysCpuCores.textContent = t('sys.threads', { count: d.cpu_cores ?? '—' });
    const cInfo = applySysBar('sys-cpu-bar', 'sys-cpu-track', cpu, 'series-cdx', 75, 90, false);
    if (sysCpuPct) {
      sysCpuPct.className = ['pct', 'series-cdx', cInfo.toneCls, 'tabular'].filter(Boolean).join(' ');
      animateUsageNumber('sys-cpu-pct', cpu);
    }
    renderSparkline(sysCpuSpark, cpuHistory);

    const usedGb = ((Number(d.ram_used_mb) || 0) / 1024).toFixed(1);
    const totalGb = ((Number(d.ram_total_mb) || 0) / 1024).toFixed(1);
    if (sysRamGb) sysRamGb.textContent = `${usedGb} / ${totalGb} ${t('common.gb')}`;
    const rInfo = applySysBar('sys-ram-bar', 'sys-ram-track', ram, 'series-agy', 80, 92, false);
    if (sysRamPct) {
      sysRamPct.className = ['pct', 'series-agy', rInfo.toneCls, 'tabular'].filter(Boolean).join(' ');
      animateUsageNumber('sys-ram-pct', ram);
    }
    renderSparkline(sysRamSpark, ramHistory);

    if (sysDiskLabel) sysDiskLabel.textContent = d.disk_label || 'C:';
    const dInfo = applySysBar('sys-disk-bar', 'sys-disk-track', disk, 'series-cdx', 80, 92, false);
    if (sysDiskPct) {
      sysDiskPct.className = ['sys-mini-val', dInfo.toneCls, 'tabular'].filter(Boolean).join(' ');
      animateUsageNumber('sys-disk-pct', disk);
    }
    if (sysDiskSub) {
      const freeGb = (Number(d.disk_free_gb) || 0).toFixed(0);
      const diskTot = (Number(d.disk_total_gb) || 0).toFixed(0);
      sysDiskSub.textContent = t('sys.diskFree', { free: freeGb, total: diskTot });
    }

    if (sysNetType) {
      sysNetType.textContent = d.net_type === 'ethernet' ? 'Ethernet' : d.net_type === 'offline' ? t('sys.offline') : 'Wi-Fi';
    }
    if (sysNetRx) sysNetRx.textContent = fmtRate(d.net_rx_kbps);
    if (sysNetTx) sysNetTx.textContent = fmtRate(d.net_tx_kbps);

    if (sysProcCount) sysProcCount.textContent = t('sys.processes', { count: d.process_count ?? 0 });
    renderSysTopProcs(d, false);

    if (sysUptime) sysUptime.textContent = t('sys.uptime', { value: formatUptime(d.uptime_seconds) });
  }

  async function refreshSystemDetail(manual = false) {
    if (!invoke) return;
    if (manual) triggerRefreshSpinOnce(sysRefresh);
    try {
      const detail = await invoke('get_system_detail');
      renderSystemDetail(detail, true);
      if (manual) pulseSysCards();
      // One fast follow-up sample when CPU deltas are initially 0
      if (
        !sysCpuWarmupDone &&
        activePopup === 'sys' &&
        Array.isArray(detail?.top_cpu_processes) &&
        detail.top_cpu_processes.length > 0 &&
        detail.top_cpu_processes.every((p) => !(Number(p.cpu_percent) > 0))
      ) {
        sysCpuWarmupDone = true;
        clearTimeout(sysCpuWarmupTimer);
        sysCpuWarmupTimer = setTimeout(() => {
          if (activePopup === 'sys') refreshSystemDetail(false);
        }, 350);
      }
    } catch (_) {}
  }

  // ---------- PER-APP AUDIO MIXER (#control-panel) ----------
  function sendSessionVolumeThrottled(sessionId, percent, immediate = false) {
    const clamped = Math.max(0, Math.min(100, Math.round(Number(percent) || 0)));
    sessionVolPending.set(sessionId, clamped);
    if (immediate) {
      const t = sessionVolTimers.get(sessionId);
      if (t) {
        clearTimeout(t);
        sessionVolTimers.delete(sessionId);
      }
      sessionVolPending.delete(sessionId);
      invoke?.('set_session_volume', { sessionId, percent: clamped }).catch(() => {});
      return;
    }
    if (sessionVolTimers.has(sessionId)) return;
    sessionVolTimers.set(sessionId, setTimeout(() => {
      sessionVolTimers.delete(sessionId);
      const val = sessionVolPending.get(sessionId);
      sessionVolPending.delete(sessionId);
      if (val !== undefined) {
        invoke?.('set_session_volume', { sessionId, percent: val }).catch(() => {});
      }
    }, 45));
  }

  function volSvgFor(muted, pct) {
    if (muted || pct === 0) return SVG_VOL_MUTE;
    if (pct < 45) return SVG_VOL_LOW;
    return SVG_VOL_ON;
  }

  function patchAudioRow(row, s) {
    const isMuted = Boolean(s.muted);
    const pct = Math.max(0, Math.min(100, Math.round(Number(s.volume_percent) || 0)));
    const sliderVal = isMuted ? 0 : pct;

    row.classList.toggle('is-muted', isMuted);
    row.classList.toggle('is-active', Boolean(s.is_active));

    const muteBtn = row.querySelector('.ctrl-app-mute');
    if (muteBtn) {
      muteBtn.innerHTML = volSvgFor(isMuted, pct);
      muteBtn.setAttribute('aria-pressed', String(isMuted));
      const dispName = localizeAudioSessionName(s);
      muteBtn.setAttribute('aria-label', t(isMuted ? 'ctrl.unmuteApp' : 'ctrl.muteApp', { name: dispName }));
    }
    const nameEl = row.querySelector('.ctrl-app-name');
    if (nameEl) {
      const dispName = localizeAudioSessionName(s);
      nameEl.textContent = dispName;
      nameEl.title = dispName;
    }
    const pctEl = row.querySelector('.ctrl-app-pct');
    if (pctEl) pctEl.textContent = isMuted ? t('common.off') : `${pct}%`;

    const slider = row.querySelector('.ctrl-app-slider');
    if (slider && draggingSessionId !== s.session_id) {
      slider.value = String(sliderVal);
      slider.style.setProperty('--vol-pct', `${sliderVal}%`);
    }
  }

  function buildAudioRow(s) {
    const sid = String(s.session_id || '');
    const isMuted = Boolean(s.muted);
    const pct = Math.max(0, Math.min(100, Math.round(Number(s.volume_percent) || 0)));
    const sliderVal = isMuted ? 0 : pct;
    const dispName = localizeAudioSessionName(s);

    const row = document.createElement('div');
    row.className = 'ctrl-app-row' + (isMuted ? ' is-muted' : '') + (s.is_active ? ' is-active' : '');
    row.dataset.sessionId = sid;

    const top = document.createElement('div');
    top.className = 'ctrl-app-top';

    const icoWrap = document.createElement('div');
    icoWrap.className = 'ctrl-app-ico';
    if (s.icon) {
      const img = document.createElement('img');
      img.src = s.icon;
      img.alt = '';
      icoWrap.appendChild(img);
    } else {
      icoWrap.textContent = dispName.trim().slice(0, 1).toUpperCase();
    }

    const nameEl = document.createElement('span');
    nameEl.className = 'ctrl-app-name';
    nameEl.textContent = dispName;
    nameEl.title = dispName;

    const muteBtn = document.createElement('button');
    muteBtn.className = 'ctrl-app-mute';
    muteBtn.type = 'button';
    muteBtn.setAttribute('aria-label', t(isMuted ? 'ctrl.unmuteApp' : 'ctrl.muteApp', { name: dispName }));
    muteBtn.setAttribute('aria-pressed', String(isMuted));
    muteBtn.innerHTML = volSvgFor(isMuted, pct);

    const pctEl = document.createElement('span');
    pctEl.className = 'ctrl-app-pct tabular';
    pctEl.textContent = isMuted ? t('common.off') : `${pct}%`;

    top.appendChild(icoWrap);
    top.appendChild(nameEl);
    top.appendChild(muteBtn);
    top.appendChild(pctEl);

    const slider = document.createElement('input');
    slider.className = 'ctrl-app-slider ctrl-slider';
    slider.type = 'range';
    slider.min = '0';
    slider.max = '100';
    slider.value = String(sliderVal);
    slider.style.setProperty('--vol-pct', `${sliderVal}%`);
    slider.setAttribute('aria-label', t('ctrl.volumeApp', { name: dispName }));

    const startDrag = () => {
      draggingSessionId = sid;
      slider.classList.add('is-dragging');
    };
    slider.addEventListener('pointerdown', startDrag);
    slider.addEventListener('mousedown', startDrag);

    slider.addEventListener('input', (e) => {
      const val = Math.max(0, Math.min(100, Math.round(Number(e.target.value) || 0)));
      s.volume_percent = val;
      s.muted = val === 0;
      row.classList.toggle('is-muted', val === 0);
      slider.style.setProperty('--vol-pct', `${val}%`);
      pctEl.textContent = val === 0 ? t('common.off') : `${val}%`;
      muteBtn.innerHTML = volSvgFor(val === 0, val);
      muteBtn.setAttribute('aria-pressed', String(val === 0));
      muteBtn.setAttribute('aria-label', t(val === 0 ? 'ctrl.unmuteApp' : 'ctrl.muteApp', { name: localizeAudioSessionName(s) }));
      sendSessionVolumeThrottled(sid, val, false);
    });

    slider.addEventListener('change', (e) => {
      const val = Math.max(0, Math.min(100, Math.round(Number(e.target.value) || 0)));
      sendSessionVolumeThrottled(sid, val, true);
    });

    muteBtn.addEventListener('click', async (e) => {
      e.stopPropagation();
      try {
        const res = await invoke?.('toggle_session_mute', { sessionId: sid });
        s.muted = typeof res === 'boolean' ? res : !s.muted;
        patchAudioRow(row, s);
      } catch (err) {
        showToast(String(err) || t('ctrl.muteFailed'));
      }
    });

    row.appendChild(top);
    row.appendChild(slider);
    return row;
  }

  function renderAudioSessions() {
    if (!ctrlAppsList) return;
    if (ctrlAppsCount) ctrlAppsCount.textContent = String(audioSessions.length);
    ctrlAppsEmpty?.classList.toggle('hidden', audioSessions.length > 0);

    // Preserve active DOM during slider drag so pointer capture never drops
    const existingRows = Array.from(ctrlAppsList.querySelectorAll('.ctrl-app-row'));
    const existingIds = existingRows.map((r) => r.dataset.sessionId || '');
    const nextIds = audioSessions.map((s) => String(s.session_id || ''));
    const sameOrder =
      existingIds.length === nextIds.length &&
      existingIds.every((id, i) => id === nextIds[i]);

    if (sameOrder) {
      audioSessions.forEach((s, i) => patchAudioRow(existingRows[i], s));
      return;
    }

    if (draggingSessionId) {
      audioRenderDeferred = true;
      audioSessions.forEach((s) => {
        if (s.session_id === draggingSessionId) return;
        const match = existingRows.find((r) => r.dataset.sessionId === String(s.session_id));
        if (match) patchAudioRow(match, s);
      });
      return;
    }

    audioRenderDeferred = false;
    ctrlAppsList.innerHTML = '';
    audioSessions.forEach((s) => {
      ctrlAppsList.appendChild(buildAudioRow(s));
    });

    syncHitRects();
  }

  async function refreshAudioSessions() {
    if (!invoke || !ctrlAppsList) return;
    try {
      const list = await invoke('get_audio_sessions');
      audioSessions = Array.isArray(list) ? list : [];
      if (activePopup === 'control') {
        renderAudioSessions();
      }
    } catch (_) {}
  }

  function renderControlPanel() {
    const isOffline = systemState.net_type === 'offline';
    if (ctrlNetTile) ctrlNetTile.classList.toggle('is-offline', isOffline);

    if (systemState.net_type === 'ethernet') {
      ctrlNetIcon.className = 'ctrl-badge';
      ctrlNetIcon.innerHTML = SVG_ETH;
      ctrlNetTitle.textContent = 'Ethernet';
      ctrlNetSub.textContent = t('ctrl.connected');
    } else if (isOffline) {
      ctrlNetIcon.className = 'ctrl-badge offline';
      ctrlNetIcon.innerHTML = SVG_OFFLINE;
      ctrlNetTitle.textContent = t('ctrl.offline');
      ctrlNetSub.textContent = t('ctrl.notConnected');
    } else {
      ctrlNetIcon.className = 'ctrl-badge';
      ctrlNetIcon.innerHTML = SVG_WIFI;
      ctrlNetTitle.textContent = 'Wi-Fi';
      ctrlNetSub.textContent = t('ctrl.connected');
    }

    const isMuted = Boolean(systemState.muted);
    const volVal = isMuted ? 0 : (Number(systemState.volume_percent) || 0);
    ctrlMuteBtn.innerHTML = isMuted ? SVG_VOL_MUTE : systemState.volume_percent < 45 ? SVG_VOL_LOW : SVG_VOL_ON;
    ctrlMuteBtn.classList.toggle('is-muted', isMuted);
    ctrlMuteBtn.setAttribute('aria-pressed', String(isMuted));

    if (!volumeDragging) {
      ctrlVolSlider.value = String(volVal);
      syncVolumeSliderVar(volVal);
    }
    ctrlVolVal.textContent = isMuted ? t('common.off') : `${systemState.volume_percent}%`;
    if (ctrlAppsEmpty) ctrlAppsEmpty.textContent = t('ctrl.noAudio');
  }

  function updateClock() {
    const now = new Date();
    const hh = String(now.getHours()).padStart(2, '0');
    const mm = String(now.getMinutes()).padStart(2, '0');
    trayTime.textContent = `${hh}:${mm}`;
    const locale = currentLang === 'en' ? 'en-US' : 'ru-RU';
    if (currentLang === 'en') {
      trayDate.textContent = now.toLocaleDateString(locale, { weekday: 'short', month: 'short', day: 'numeric' });
    } else {
      const wd = now.toLocaleDateString(locale, { weekday: 'short' }).replace('.', '');
      const day = now.getDate();
      const mo = now.toLocaleDateString(locale, { month: 'short' });
      trayDate.textContent = `${wd}, ${day} ${mo}`;
    }
  }

  function stepCalendarMonth(dir) {
    calMonth += dir;
    if (calMonth < 0) {
      calMonth = 11;
      calYear -= 1;
    } else if (calMonth > 11) {
      calMonth = 0;
      calYear += 1;
    }
    renderCalendar(dir);
  }

  function renderCalendar(dir = 0) {
    const first = new Date(calYear, calMonth, 1);
    const locale = currentLang === 'en' ? 'en-US' : 'ru-RU';
    calMonthTitle.textContent = first.toLocaleDateString(locale, { month: 'long', year: 'numeric' });
    const wdEls = calendarPanel?.querySelectorAll('.cal-weekdays span');
    const wdLabels = t('cal.weekdays');
    if (wdEls && Array.isArray(wdLabels)) {
      wdEls.forEach((span, i) => {
        if (wdLabels[i]) span.textContent = wdLabels[i];
      });
    }
    calDays.innerHTML = '';

    const startOffset = (first.getDay() + 6) % 7; // Monday = 0
    const daysInMonth = new Date(calYear, calMonth + 1, 0).getDate();
    const prevDays = new Date(calYear, calMonth, 0).getDate();
    const today = new Date();

    for (let i = startOffset - 1; i >= 0; i--) {
      const cell = document.createElement('div');
      cell.className = 'cal-day muted';
      cell.textContent = String(prevDays - i);
      calDays.appendChild(cell);
    }
    for (let d = 1; d <= daysInMonth; d++) {
      const cell = document.createElement('div');
      const isToday =
        d === today.getDate() && calMonth === today.getMonth() && calYear === today.getFullYear();
      cell.className = 'cal-day' + (isToday ? ' today' : '');
      cell.textContent = String(d);
      calDays.appendChild(cell);
    }
    const total = startOffset + daysInMonth;
    const rem = total % 7 === 0 ? 0 : 7 - (total % 7);
    for (let d = 1; d <= rem; d++) {
      const cell = document.createElement('div');
      cell.className = 'cal-day muted';
      cell.textContent = String(d);
      calDays.appendChild(cell);
    }

    if (dir !== 0 && !reducedMotion.matches) {
      calDays.classList.remove('is-switching-next', 'is-switching-prev');
      void calDays.offsetWidth;
      calDays.classList.add(dir > 0 ? 'is-switching-next' : 'is-switching-prev');
      clearTimeout(calSlideTimer);
      calSlideTimer = setTimeout(() => {
        calDays.classList.remove('is-switching-next', 'is-switching-prev');
      }, 240);
    }
  }

  // ---------- AI USAGE (M3 Expressive bars with --p & stop-dot) ----------
  function formatCountdown(resetUnix) {
    if (!resetUnix) return '';
    const diff = Math.floor(resetUnix - Date.now() / 1000);
    if (diff <= 0) return t('usage.resetNow');
    const d = Math.floor(diff / 86400);
    const h = Math.floor((diff % 86400) / 3600);
    const m = Math.floor((diff % 3600) / 60);
    if (d > 0) return t('usage.cdDays', { d, h });
    if (h > 0) return t('usage.cdHrs', { h, m: String(m).padStart(2, '0') });
    return t('usage.cdMins', { m: Math.max(1, m) });
  }

  function statusToneClass(pct) {
    if (pct <= 15) return 'tone-error';
    if (pct <= 30) return 'tone-warning';
    return '';
  }

  function applyBarFill(el, ratio, seriesCls, toneCls, isFull, isEmpty, isMini) {
    if (!el || el.classList.contains('hidden')) return;
    el.style.setProperty('--p', ratio);
    const delayCls = el.className.match(/bar-d\d/)?.[0] || '';
    const baseClasses = isMini ? ['mini-fill', 'm3-fill'] : ['bar-fill', 'm3-fill'];
    if (delayCls) baseClasses.push(delayCls);
    if (seriesCls) baseClasses.push(seriesCls);
    if (toneCls) baseClasses.push(toneCls);
    if (isFull) baseClasses.push('is-full');
    if (isEmpty) baseClasses.push('is-empty');
    el.className = baseClasses.join(' ');

    const track = el.parentElement;
    if (track) {
      // Set --p on .m3-track so both .m3-fill and sibling .m3-rem share it
      track.style.setProperty('--p', ratio);
      track.classList.toggle('is-full', isFull);
      track.classList.toggle('is-empty', isEmpty);
      if (seriesCls) {
        track.classList.remove('series-cdx', 'series-agy', 'series-3p', 'tone-warning', 'tone-error');
        track.classList.add(seriesCls);
        if (toneCls) track.classList.add(toneCls);
      }
    }
    const rowWrap = el.closest('.m3-bar-row');
    if (rowWrap) {
      rowWrap.classList.toggle('is-full', isFull);
      rowWrap.classList.toggle('is-empty', isEmpty);
    }
  }

  function setBarPair(barId, miniBarId, pctVal, seriesCls, hasData = true) {
    if (!hasData) {
      const bar = document.getElementById(barId);
      const mini = miniBarId ? document.getElementById(miniBarId) : null;
      applyBarFill(bar, '0', seriesCls, '', false, true, false);
      applyBarFill(mini, '0', seriesCls, '', false, true, true);
      return { clamped: null, toneCls: '' };
    }
    const clamped = Math.max(0, Math.min(100, Math.round(pctVal)));
    const ratio = (clamped / 100).toFixed(4);
    const toneCls = statusToneClass(clamped);
    const isFull = clamped >= 99;
    const isEmpty = clamped <= 0;

    const bar = document.getElementById(barId);
    const mini = miniBarId ? document.getElementById(miniBarId) : null;
    applyBarFill(bar, ratio, seriesCls, toneCls, isFull, isEmpty, false);
    applyBarFill(mini, ratio, seriesCls, toneCls, isFull, isEmpty, true);

    return { clamped, toneCls };
  }

  function setSeriesDot(id, kind, seriesCls, toneCls) {
    const el = document.getElementById(id);
    if (!el) return;
    el.className = [kind, seriesCls, toneCls].filter(Boolean).join(' ');
  }

  function setSeriesPct(id, text, seriesCls, toneCls) {
    const el = document.getElementById(id);
    if (!el) return;
    el.textContent = text;
    el.className = ['pct', seriesCls, toneCls, 'tabular'].filter(Boolean).join(' ');
  }

  function renderUsage(snap) {
    if (!snap) return;
    usageState = snap;
    const cdx = snap.codex || {};
    const agy = snap.antigravity || {};

    // Codex
    const cPlan = document.getElementById('cdx-plan');
    if (cPlan) {
      cPlan.textContent = cdx.plan_type || 'PLUS';
      cPlan.className = 'badge series-cdx';
    }

    const c5 = setBarPair('cdx-5h-bar', 'cdx-mini-b1', cdx.five_hour?.remaining_percent, 'series-cdx', Boolean(cdx.five_hour?.has_data));
    if (c5.clamped !== null) {
      setSeriesPct('cdx-5h-pct', `${c5.clamped}%`, 'series-cdx', c5.toneCls);
      animateUsageNumber('cdx-5h-pct', c5.clamped);
      animateUsageNumber('cdx-mini-5h', c5.clamped);
      setSeriesDot('cdx-mini-dot', 'mini-dot', 'series-cdx', c5.toneCls);
      setSeriesDot('cdx-head-dot', 'dot', 'series-cdx', c5.toneCls);
    } else {
      setSeriesPct('cdx-5h-pct', '—%', 'series-cdx', '');
      animateUsageNumber('cdx-5h-pct', null);
      animateUsageNumber('cdx-mini-5h', null);
      setSeriesDot('cdx-mini-dot', 'mini-dot', 'series-cdx', '');
      setSeriesDot('cdx-head-dot', 'dot', 'series-cdx', '');
    }

    const cw = setBarPair('cdx-wk-bar', 'cdx-mini-b2', cdx.weekly?.remaining_percent, 'series-cdx', Boolean(cdx.weekly?.has_data));
    if (cw.clamped !== null) {
      setSeriesPct('cdx-wk-pct', `${cw.clamped}%`, 'series-cdx', cw.toneCls);
      animateUsageNumber('cdx-wk-pct', cw.clamped);
      animateUsageNumber('cdx-mini-wk', cw.clamped, '· ');
    } else {
      setSeriesPct('cdx-wk-pct', '—%', 'series-cdx', '');
      animateUsageNumber('cdx-wk-pct', null);
      animateUsageNumber('cdx-mini-wk', null, '· ');
    }

    const cdxErr = document.getElementById('cdx-err');
    if (cdx.error) {
      cdxErr.textContent = cdx.error;
      cdxErr.classList.remove('hidden');
    } else {
      cdxErr.classList.add('hidden');
    }

    // Antigravity
    const g5 = setBarPair('agy-g5-bar', 'agy-mini-b1', agy.gemini_5h?.remaining_percent, 'series-agy', Boolean(agy.gemini_5h?.has_data));
    if (g5.clamped !== null) {
      setSeriesPct('agy-g5-pct', `${g5.clamped}%`, 'series-agy', g5.toneCls);
      animateUsageNumber('agy-g5-pct', g5.clamped);
      animateUsageNumber('agy-mini-5h', g5.clamped);
      setSeriesDot('agy-mini-dot', 'mini-dot', 'series-agy', g5.toneCls);
      setSeriesDot('agy-head-dot', 'dot', 'series-agy', g5.toneCls);
    } else {
      setSeriesPct('agy-g5-pct', '—%', 'series-agy', '');
      animateUsageNumber('agy-g5-pct', null);
      animateUsageNumber('agy-mini-5h', null);
      setSeriesDot('agy-mini-dot', 'mini-dot', 'series-agy', '');
      setSeriesDot('agy-head-dot', 'dot', 'series-agy', '');
    }

    const gw = setBarPair('agy-gw-bar', 'agy-mini-b2', agy.gemini_weekly?.remaining_percent, 'series-agy', Boolean(agy.gemini_weekly?.has_data));
    if (gw.clamped !== null) {
      setSeriesPct('agy-gw-pct', `${gw.clamped}%`, 'series-agy', gw.toneCls);
      animateUsageNumber('agy-gw-pct', gw.clamped);
      animateUsageNumber('agy-mini-wk', gw.clamped, '· ');
    } else {
      setSeriesPct('agy-gw-pct', '—%', 'series-agy', '');
      animateUsageNumber('agy-gw-pct', null);
      animateUsageNumber('agy-mini-wk', null, '· ');
    }

    const t5 = setBarPair('agy-35-bar', null, agy.third_party_5h?.remaining_percent, 'series-3p', Boolean(agy.third_party_5h?.has_data));
    setSeriesPct('agy-35-pct', t5.clamped !== null ? `${t5.clamped}%` : '—%', 'series-3p', t5.toneCls);
    animateUsageNumber('agy-35-pct', t5.clamped);

    const tw = setBarPair('agy-3w-bar', null, agy.third_party_weekly?.remaining_percent, 'series-3p', Boolean(agy.third_party_weekly?.has_data));
    setSeriesPct('agy-3w-pct', tw.clamped !== null ? `${tw.clamped}%` : '—%', 'series-3p', tw.toneCls);
    animateUsageNumber('agy-3w-pct', tw.clamped);

    const agyErr = document.getElementById('agy-err');
    if (agy.error) {
      agyErr.textContent = agy.error;
      agyErr.classList.remove('hidden');
    } else {
      agyErr.classList.add('hidden');
    }

    updateUsageCountdowns();

    if (snap.updated_at_unix > 0) {
      const dt = new Date(snap.updated_at_unix * 1000);
      const hh = String(dt.getHours()).padStart(2, '0');
      const mm = String(dt.getMinutes()).padStart(2, '0');
      document.getElementById('usage-updated').textContent = t('usage.updatedAt', { time: `${hh}:${mm}` });
    }
  }

  function updateUsageCountdowns() {
    if (!usageState) return;
    const cdx = usageState.codex || {};
    const agy = usageState.antigravity || {};
    const c5 = formatCountdown(cdx.five_hour?.reset_at_unix);
    const cw = formatCountdown(cdx.weekly?.reset_at_unix);
    document.getElementById('cdx-5h-lbl').textContent = c5 ? t('usage.5hReset', { time: c5 }) : t('usage.5h');
    document.getElementById('cdx-wk-lbl').textContent = cw ? t('usage.weeklyReset', { time: cw }) : t('usage.weekly');

    const g5 = formatCountdown(agy.gemini_5h?.reset_at_unix);
    const gw = formatCountdown(agy.gemini_weekly?.reset_at_unix);
    document.getElementById('agy-g5-lbl').textContent = g5 ? t('usage.g5Reset', { time: g5 }) : t('usage.g5');
    document.getElementById('agy-gw-lbl').textContent = gw ? t('usage.gwReset', { time: gw }) : t('usage.gw');

    const t5 = formatCountdown(agy.third_party_5h?.reset_at_unix);
    const tw = formatCountdown(agy.third_party_weekly?.reset_at_unix);
    document.getElementById('agy-35-lbl').textContent = t5 ? t('usage.t5Reset', { time: t5 }) : t('usage.t5');
    document.getElementById('agy-3w-lbl').textContent = tw ? t('usage.twReset', { time: tw }) : t('usage.tw');
  }

  async function doUsageRefresh() {
    if (!invoke) return;
    usageRefresh.classList.remove('spin-once');
    usageRefresh.classList.add('spinning');
    try {
      const fresh = await invoke('refresh_usage_now');
      renderUsage(fresh);
      pulseUsageCards();
      showToast(t('usage.refreshed'));
    } catch (e) {
      showToast(t('usage.refreshError'));
    } finally {
      usageRefresh.classList.remove('spinning');
      triggerRefreshSpinOnce();
    }
  }

  // ---------- DYNAMIC CLICK-THROUGH HIT RECTS ----------
  let lastHitJson = '';

  function getUnscaledStageRect(el) {
    let left = 0;
    let top = 0;
    let cur = el;
    while (cur && cur !== stage) {
      left += cur.offsetLeft || 0;
      top += cur.offsetTop || 0;
      cur = cur.offsetParent;
    }
    if (cur !== stage) {
      const sr = stage.getBoundingClientRect();
      const r = el.getBoundingClientRect();
      return { left: r.left - sr.left, top: r.top - sr.top, width: r.width, height: r.height };
    }
    return { left, top, width: el.offsetWidth, height: el.offsetHeight };
  }

  function pushRect(list, el, padTop = 0, padX = 0, padBottom = 0, useOffsetBox = false) {
    if (!el || el.classList.contains('hidden') || el.dataset.state === 'closing') return;
    let r;
    if (useOffsetBox && el.dataset.state === 'opening') {
      r = getUnscaledStageRect(el);
    } else {
      const br = el.getBoundingClientRect();
      r = { left: br.left, top: br.top, width: br.width, height: br.height };
    }
    if (r.width <= 0 || r.height <= 0) return;
    list.push({
      x: r.left - padX,
      y: r.top - padTop,
      w: r.width + padX * 2,
      h: r.height + padTop + padBottom,
    });
  }

  function syncHitRects() {
    if (!invoke) return;
    const rects = [];
    // When dock row is auto-hidden, drop dock & collapsed AI Usage rects for pure click-through
    const isRowHidden = dockHidden || Boolean(bottomRow?.classList.contains('dock-hidden'));
    if (!isRowHidden) {
      // Headroom for M3 Expressive hover lift (-3..-4px), neighbor cushion and launch bounce
      pushRect(rects, dockShell, 10, 8, 6);

      // Unified carousel widget: collapsed/closing pushes ONLY summary capsule; open pushes active sheet
      const usageOpen =
        (usageExpanded || Boolean(usageMorph?.classList.contains('expanded'))) &&
        usageSheet &&
        usageSheet.dataset.state !== 'closing';
      const sysOpen =
        (sysExpanded || Boolean(sysMorph?.classList.contains('expanded'))) &&
        sysSheet &&
        sysSheet.dataset.state !== 'closing';

      if (usageOpen) {
        pushRect(rects, usageSheet, 4, 4, 4, true);
      }
      if (sysOpen) {
        pushRect(rects, sysSheet, 4, 4, 4, true);
      }
      pushRect(rects, widgetBarToggle || widgetSlot || usageMorph, 4, 4, 4);
    }

    pushRect(rects, startPanel, 2, 2, 2, true);
    pushRect(rects, trayPanel, 2, 2, 2, true);
    pushRect(rects, controlPanel, 2, 2, 2, true);
    pushRect(rects, calendarPanel, 2, 2, 2, true);
    pushRect(rects, settingsPanel, 2, 2, 2, true);
    pushRect(rects, powerPanel, 2, 2, 2, true);
    pushRect(rects, winPickerPanel, 2, 2, 2, true);
    pushRect(rects, ctxMenu, 2, 2, 2, true);
    pushRect(rects, dockCtxMenu, 2, 2, 2, true);
    pushRect(rects, trayCtxMenu, 2, 2, 2, true);

    const isDragging = Boolean(dragState && dragState.active);
    const hasPopupOpen =
      isDragging ||
      Boolean(activePopup) ||
      isElOpen(ctxMenu) ||
      isElOpen(dockCtxMenu) ||
      isElOpen(trayCtxMenu) ||
      isElOpen(powerPanel);

    const dpr = window.devicePixelRatio || 1;
    const payload = JSON.stringify({ rects, dpr, hasPopupOpen, isDragging });
    if (payload === lastHitJson) return;
    lastHitJson = payload;
    invoke('set_hit_rects', {
      rects,
      dpr,
      hasPopupOpen,
      isDragging,
    }).catch(() => {});
  }

  function scheduleHitRectSync(durationMs = 380) {
    syncHitRects();
    const myToken = ++hitSyncToken;
    if (hitSyncRaf) {
      cancelAnimationFrame(hitSyncRaf);
      hitSyncRaf = null;
    }
    if (reducedMotion.matches) {
      hitSyncRaf = requestAnimationFrame(() => {
        hitSyncRaf = null;
        if (myToken === hitSyncToken) syncHitRects();
      });
      return;
    }
    const start = performance.now();
    function tick() {
      if (myToken !== hitSyncToken) return;
      syncHitRects();
      if (performance.now() - start < durationMs) {
        hitSyncRaf = requestAnimationFrame(tick);
      } else {
        hitSyncRaf = null;
      }
    }
    hitSyncRaf = requestAnimationFrame(tick);
  }

  const ro = new ResizeObserver(() => syncHitRects());
  if (dockShell) ro.observe(dockShell);
  if (widgetSlot) ro.observe(widgetSlot);
  if (usageMorph) ro.observe(usageMorph);
  if (sysMorph) ro.observe(sysMorph);
  window.addEventListener('resize', () => syncHitRects());

  // ---------- EVENT WIRING ----------
  // M3 Ripple delegation & Neighbor Cushion for all dock icons and Start button
  dockIconsWrap?.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    const btn = e.target.closest('.dock-icon, .dock-start-btn');
    if (btn) spawnRipple(btn, e);
  });

  dockIconsWrap?.addEventListener('pointerover', (e) => {
    const btn = e.target.closest('.dock-icon');
    applyNeighborCushion(btn);
  });

  dockIconsWrap?.addEventListener('pointerleave', clearNeighborCushion);

  dockStartBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    setMode(activePopup === 'start' ? null : 'start');
  });

  dockTrayBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    setMode(activePopup === 'tray' ? null : 'tray');
  });

  dockLangBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    invoke?.('switch_keyboard_lang_cmd').then(() => setTimeout(refreshSystem, 120)).catch(() => {});
  });

  dockCtrlBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    setMode(activePopup === 'control' ? null : 'control');
  });

  // Mouse wheel volume control on Wi-Fi / Sound tray button (±4%)
  dockCtrlBtn.addEventListener('wheel', (e) => {
    e.preventDefault();
    e.stopPropagation();
    const delta = e.deltaY < 0 ? 4 : -4;
    const base = systemState.muted && delta > 0 ? 0 : (Number(systemState.volume_percent) || 0);
    const next = Math.max(0, Math.min(100, base + delta));
    if (next === systemState.volume_percent && systemState.muted === (next === 0)) return;
    systemState.volume_percent = next;
    systemState.muted = next === 0;
    renderSystem();
    syncVolumeSliderVar(next);
    nudgeVolumeIcon();
    invoke?.('set_volume_cmd', { percent: next }).catch(() => {});
  }, { passive: false });

  dockClockBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    setMode(activePopup === 'calendar' ? null : 'calendar');
  });

  // Unified double-stack widget carousel (AI Usage <-> Система)
  widgetDotUsage?.addEventListener('click', (e) => {
    e.stopPropagation();
    applyActiveWidget('usage', true);
  });

  widgetDotSys?.addEventListener('click', (e) => {
    e.stopPropagation();
    applyActiveWidget('sys', true);
  });

  widgetBarToggle?.addEventListener('click', (e) => {
    if (e.target.closest('[data-widget]')) return;
    e.stopPropagation();
    setMode(activePopup === activeWidget ? null : activeWidget);
  });

  widgetBarToggle?.addEventListener('keydown', (e) => {
    if (e.target !== widgetBarToggle) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      e.stopPropagation();
      setMode(activePopup === activeWidget ? null : activeWidget);
    }
  });

  widgetBarToggle?.addEventListener('wheel', (e) => {
    if (Math.abs(e.deltaY) < 4 && Math.abs(e.deltaX) < 4) return;
    e.preventDefault();
    e.stopPropagation();
    toggleActiveWidgetByWheel();
  }, { passive: false });

  usageCollapse?.addEventListener('click', (e) => {
    e.stopPropagation();
    setMode(null);
  });

  usageRefresh?.addEventListener('click', (e) => {
    e.stopPropagation();
    doUsageRefresh();
  });

  // Clickable CPU / RAM sort cards in #sys-sheet
  const bindSysCard = (cardEl, mode) => {
    if (!cardEl) return;
    cardEl.addEventListener('click', (e) => {
      e.stopPropagation();
      setSysSortMode(mode);
    });
    cardEl.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        e.stopPropagation();
        setSysSortMode(mode);
      }
    });
  };
  bindSysCard(sysCardCpu, 'cpu');
  bindSysCard(sysCardRam, 'ram');

  sysRefresh?.addEventListener('click', (e) => {
    e.stopPropagation();
    refreshSystemDetail(true);
  });

  sysOpenTaskmgr?.addEventListener('click', (e) => {
    e.stopPropagation();
    invoke?.('launch_app_cmd', { path: 'taskmgr.exe', asAdmin: false }).catch((err) => showToast(String(err)));
    setMode(null);
  });

  sysCollapse?.addEventListener('click', (e) => {
    e.stopPropagation();
    setMode(null);
  });

  // Dedicated Settings panel controls
  settingsClose?.addEventListener('click', (e) => {
    e.stopPropagation();
    setMode(null);
  });

  bindSwitch(setReplaceTaskbar, 'set_replace_taskbar');
  bindSwitch(setInterceptWin, 'set_intercept_win_key', (eff) => {
    winKeyEnabled = Boolean(eff);
  });
  bindSwitch(setAutostart, 'set_autostart');

  setOpenWinSettings?.addEventListener('click', (e) => {
    e.stopPropagation();
    invoke?.('launch_uri_cmd', { uri: 'ms-settings:' }).catch(() => {});
    setMode(null);
  });

  setOpenConfigDir?.addEventListener('click', (e) => {
    e.stopPropagation();
    invoke?.('open_config_dir').catch((err) => showToast(String(err)));
  });

  setRefreshUsage?.addEventListener('click', (e) => {
    e.stopPropagation();
    doUsageRefresh();
  });

  setQuit?.addEventListener('click', (e) => {
    e.stopPropagation();
    invoke?.('quit_app');
  });

  appSearch.addEventListener('input', (e) => {
    const val = e.target.value;
    searchClear.classList.toggle('hidden', !val);
    searchEnterHint?.classList.toggle('hidden', !val.trim());
    renderStart(val);
  });

  appSearch.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      setMode(null);
    } else if (e.key === 'Enter') {
      const firstTile = startGridTop.querySelector('.app-tile') || startGridRest.querySelector('.app-tile');
      firstTile?.click();
    }
  });

  searchClear.addEventListener('click', () => {
    appSearch.value = '';
    searchClear.classList.add('hidden');
    searchEnterHint?.classList.add('hidden');
    renderStart('');
    appSearch.focus();
  });

  document.getElementById('btn-phone')?.addEventListener('click', () => {
    invoke?.('launch_uri_cmd', { uri: 'ms-phone:' }).catch(() => showToast(t('toast.phoneNotFound')));
    setMode(null);
  });

  document.getElementById('btn-exit-start')?.addEventListener('click', () => {
    invoke?.('quit_app');
  });

  btnSizeToggle?.addEventListener('click', (e) => {
    e.stopPropagation();
    toggleSizeMode();
  });

  btnDockMode?.addEventListener('click', (e) => {
    e.stopPropagation();
    cycleDockMode();
  });

  // Appearance controls delegation (palette swatches + theme/size segmented buttons)
  document.addEventListener('click', (e) => {
    const palBtn = e.target.closest('.pal-swatch-btn[data-palette]');
    if (palBtn) {
      e.stopPropagation();
      const nextPal = palBtn.getAttribute('data-palette');
      if (VALID_PALETTES.has(nextPal)) {
        triggerSwatchPop(palBtn);
        applyAppearance(nextPal, themeMode, true);
        invoke?.('set_palette', { palette: nextPal }).catch(() => {});
      }
      return;
    }

    const themeBtn = e.target.closest('.seg-btn[data-theme]');
    if (themeBtn) {
      e.stopPropagation();
      const nextTheme = themeBtn.getAttribute('data-theme') === 'light' ? 'light' : 'dark';
      applyAppearance(paletteMode, nextTheme, true);
      invoke?.('set_theme', { theme: nextTheme }).catch(() => {});
      return;
    }

    const sizeBtn = e.target.closest('.seg-btn[data-size]');
    if (sizeBtn) {
      e.stopPropagation();
      const nextSize = sizeBtn.getAttribute('data-size');
      setSizeMode(nextSize);
      return;
    }

    const dockModeBtn = e.target.closest('.seg-btn[data-dock-mode]');
    if (dockModeBtn) {
      e.stopPropagation();
      setDockMode(dockModeBtn.getAttribute('data-dock-mode'));
      return;
    }

    const widgetBtn = e.target.closest('.seg-btn[data-active-widget]');
    if (widgetBtn) {
      e.stopPropagation();
      applyActiveWidget(widgetBtn.getAttribute('data-active-widget'), true);
      return;
    }

    const langBtn = e.target.closest('.seg-btn[data-lang]');
    if (langBtn) {
      e.stopPropagation();
      applyLanguage(langBtn.getAttribute('data-lang'), { persist: true });
    }
  });

  // Never show WebView2's native browser context menu anywhere except text inputs
  document.addEventListener('contextmenu', (e) => {
    if (e.target && e.target.tagName === 'INPUT') return;
    e.preventDefault();
  });

  document.getElementById('btn-start-wifi')?.addEventListener('click', () => {
    invoke?.('launch_uri_cmd', { uri: 'ms-settings:network-wifi' }).catch(() => {});
    setMode(null);
  });

  document.getElementById('btn-start-settings')?.addEventListener('click', (e) => {
    e.stopPropagation();
    setMode(activePopup === 'settings' ? null : 'settings');
  });

  btnStartPower?.addEventListener('click', (e) => {
    e.stopPropagation();
    const shouldOpen = !isElOpen(powerPanel);
    if (shouldOpen) {
      const sRect = stage.getBoundingClientRect();
      const spRect = startPanel.getBoundingClientRect();
      powerPanel.style.left = `${Math.min(sRect.width - 224, spRect.right - sRect.left - 212)}px`;
      powerPanel.style.bottom = '132px';
      powerPanel.style.top = 'auto';
      powerPanel.style.transformOrigin = 'bottom right';
      openAnimated(powerPanel, 'power');
      btnStartPower.classList.add('is-active');
      btnStartPower.setAttribute('aria-expanded', 'true');
    } else {
      closeAnimated(powerPanel, 'power');
      btnStartPower.classList.remove('is-active');
      btnStartPower.setAttribute('aria-expanded', 'false');
    }
  });

  powerPanel.querySelectorAll('.ctx-item').forEach((btn) => {
    btn.addEventListener('click', (e) => {
      e.stopPropagation();
      const action = btn.getAttribute('data-power');
      closeAnimated(powerPanel, 'power');
      btnStartPower?.classList.remove('is-active');
      btnStartPower?.setAttribute('aria-expanded', 'false');
      if (action === 'quit') {
        invoke?.('quit_app');
        return;
      }
      invoke?.('power_action_cmd', { action }).catch((err) => showToast(String(err)));
      setMode(null);
    });
  });

  document.getElementById('ctrl-net-open')?.addEventListener('click', () => {
    invoke?.('launch_uri_cmd', { uri: 'ms-settings:network' }).catch(() => {});
    setMode(null);
  });

  ctrlMuteBtn.addEventListener('click', async () => {
    try {
      const muted = await invoke('toggle_mute_cmd');
      systemState.muted = Boolean(muted);
      renderSystem();
      nudgeVolumeIcon();
    } catch (_) {}
  });

  const endVolDrag = () => {
    volumeDragging = false;
    ctrlVolSlider?.classList.remove('is-dragging');
    if (draggingSessionId) {
      const prevSid = draggingSessionId;
      draggingSessionId = null;
      ctrlAppsList?.querySelectorAll('.ctrl-app-slider.is-dragging').forEach((s) => s.classList.remove('is-dragging'));
      const pending = sessionVolPending.get(prevSid);
      if (pending !== undefined) sendSessionVolumeThrottled(prevSid, pending, true);
      if (audioRenderDeferred) renderAudioSessions();
    }
  };
  ctrlVolSlider.addEventListener('pointerdown', () => {
    volumeDragging = true;
    ctrlVolSlider.classList.add('is-dragging');
  });
  ctrlVolSlider.addEventListener('mousedown', () => {
    volumeDragging = true;
    ctrlVolSlider.classList.add('is-dragging');
  });
  window.addEventListener('pointerup', endVolDrag);
  window.addEventListener('mouseup', endVolDrag);
  ctrlVolSlider.addEventListener('input', (e) => {
    const val = Number(e.target.value);
    systemState.volume_percent = val;
    systemState.muted = val === 0;
    syncVolumeSliderVar(val);
    ctrlVolVal.textContent = val === 0 ? t('common.off') : `${val}%`;
    ctrlMuteBtn.classList.toggle('is-muted', val === 0);
    ctrlMuteBtn.setAttribute('aria-pressed', String(val === 0));
    invoke?.('set_volume_cmd', { percent: val }).catch(() => {});
  });

  document.getElementById('cal-prev')?.addEventListener('click', () => stepCalendarMonth(-1));
  document.getElementById('cal-next')?.addEventListener('click', () => stepCalendarMonth(1));
  document.getElementById('cal-today')?.addEventListener('click', () => {
    const now = new Date();
    const prevKey = calYear * 12 + calMonth;
    const nextKey = now.getFullYear() * 12 + now.getMonth();
    const dir = nextKey === prevKey ? 0 : (nextKey > prevKey ? 1 : -1);
    calYear = now.getFullYear();
    calMonth = now.getMonth();
    renderCalendar(dir);
  });

  // Mouse wheel switches calendar months with directional slide+fade
  calendarPanel?.addEventListener('wheel', (e) => {
    e.preventDefault();
    e.stopPropagation();
    stepCalendarMonth(e.deltaY > 0 ? 1 : -1);
  }, { passive: false });

  stage.addEventListener('click', (e) => {
    if (justDragged) return;
    if (e.target === stage) {
      setMode(null);
    } else if (
      !ctxMenu.contains(e.target) &&
      !dockCtxMenu.contains(e.target) &&
      !trayCtxMenu.contains(e.target) &&
      !powerPanel.contains(e.target) &&
      !(btnStartPower && btnStartPower.contains(e.target))
    ) {
      hideCtxMenus();
    }
  });

  startPanel?.addEventListener('dragstart', (e) => e.preventDefault());

  window.addEventListener('pointermove', (e) => {
    if (!dragState) return;
    if (!dragState.active) {
      const dist = Math.hypot(e.clientX - dragState.startX, e.clientY - dragState.startY);
      if (dist > 8) {
        beginAppDrag(e.clientX, e.clientY);
      }
      return;
    }
    positionDragGhost(e.clientX, e.clientY);
    updateDragTarget(e.clientX, e.clientY);
  });

  window.addEventListener('pointerup', async (e) => {
    if (!dragState) return;
    const cur = dragState;
    if (!cur.active) {
      dragState = null;
      return;
    }

    justDragged = true;
    setTimeout(() => { justDragged = false; }, 120);

    const canPin = !cur.isPinned && !isAlreadyPinnedStart(cur.entry) && Boolean(cur.entry.path);
    const overFav = canPin && (isPointInEl(e.clientX, e.clientY, startDropZone) || isPointInEl(e.clientX, e.clientY, startPinnedBlock));
    const outsideStart = !isPointInEl(e.clientX, e.clientY, startPanel);

    cancelAppDrag();

    if (!invoke) return;
    if (overFav) {
      try {
        pinnedStart = await invoke('toggle_pin_start', { entry: cur.entry });
        renderStart(appSearch.value);
        showToast(t('drag.addedFav', { name: cur.entry.name }));
      } catch (err) {
        showToast(String(err));
      }
    } else if (outsideStart) {
      try {
        const dpr = window.devicePixelRatio || 1;
        const dropX = Math.round((window.screenX + e.clientX) * dpr);
        const dropY = Math.round((window.screenY + e.clientY) * dpr);
        const msg = await invoke('create_desktop_shortcut', {
          name: cur.entry.name || '',
          path: cur.entry.path || '',
          target: cur.entry.target || '',
          isUwp: Boolean(cur.entry.is_uwp),
          dropX,
          dropY,
        });
        showToast(msg || t('drag.shortcutCreated', { name: cur.entry.name }));
      } catch (err) {
        showToast(String(err));
      }
    }
  });

  window.addEventListener('pointercancel', () => {
    if (dragState?.active) {
      cancelAppDrag();
    } else {
      dragState = null;
    }
  });

  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      if (dragState?.active) {
        cancelAppDrag();
      } else if (
        isElOpen(ctxMenu) ||
        isElOpen(dockCtxMenu) ||
        isElOpen(trayCtxMenu) ||
        isElOpen(powerPanel)
      ) {
        hideCtxMenus();
      } else if (activePopup) {
        setMode(null);
      }
    }
  });

  // ---------- POLLING & BOOTSTRAP ----------
  async function refreshWindows() {
    if (!invoke) return;
    try {
      runningWindows = await invoke('get_running_windows');
      renderDock();
      if (activePopup === 'tray') renderTray(false);
    } catch (_) {}
  }

  async function refreshSystem() {
    if (!invoke) return;
    try {
      systemState = await invoke('get_system_snapshot');
      if (activePopup !== 'sys') {
        pushHistory(cpuHistory, systemState.cpu_percent);
        pushHistory(ramHistory, systemState.ram_percent);
      }
      renderSystem();
    } catch (_) {}
  }

  async function init() {
    applyAppearance('blue', 'dark', false);
    applySizeMode('compact');
    applyDockMode('smart');
    applyActiveWidget('usage', false);
    setSysSortMode('ram');
    applyLanguage('ru', { persist: false });
    syncVolumeSliderVar(systemState.volume_percent);
    updateClock();
    setInterval(updateClock, 1000);
    setInterval(updateUsageCountdowns, 30000);

    if (listen) {
      await listen('usage://updated', (ev) => renderUsage(ev.payload));
      await listen('apps://updated', (ev) => {
        installedApps = ev.payload || [];
        if (activePopup === 'start') renderStart(appSearch.value);
      });
      await listen('pins://start-updated', (ev) => {
        pinnedStart = ev.payload || [];
        if (activePopup === 'start') renderStart(appSearch.value);
      });
      await listen('pins://dock-updated', (ev) => {
        pinnedDock = ev.payload || [];
        renderDock();
      });
      await listen('appearance://updated', (ev) => {
        const p = ev.payload || {};
        applyAppearance(p.palette ?? paletteMode, p.theme ?? themeMode, true);
        if (p.size_mode) applySizeMode(p.size_mode);
      });
      await listen('dock://mode-updated', (ev) => {
        applyDockMode(typeof ev.payload === 'string' ? ev.payload : ev.payload?.mode);
      });
      await listen('dock://visibility', (ev) => {
        const p = ev.payload || {};
        setDockVisibility(Boolean(p.hidden));
      });
      await listen('dock://toggle-start', () => {
        setMode(activePopup === 'start' ? null : 'start');
      });
      await listen('dock://win-key-updated', (ev) => {
        winKeyEnabled = Boolean(ev.payload?.enabled ?? ev.payload);
        applySwitchState(setInterceptWin, winKeyEnabled);
      });
      await listen('dock://active-widget-updated', (ev) => {
        applyActiveWidget(typeof ev.payload === 'string' ? ev.payload : ev.payload?.widget, false);
      });
      await listen('dock://language-updated', (ev) => {
        const nextLang = typeof ev.payload === 'string' ? ev.payload : ev.payload?.language;
        if (nextLang) applyLanguage(nextLang, { persist: false });
      });
      await listen('dock://window-bounds-changed', () => {
        syncHitRects();
        scheduleHitSync(300);
      });
      await listen('dock://dismiss-popups', () => {
        setMode(null);
      });
    }

    if (invoke) {
      try {
        const boot = await invoke('get_bootstrap');
        pinnedDock = boot.pinned_dock || [];
        pinnedStart = boot.pinned_start || [];
        installedApps = boot.installed_apps || [];
        runningWindows = boot.running_windows || [];
        if (boot.system) {
          systemState = boot.system;
          pushHistory(cpuHistory, systemState.cpu_percent);
          pushHistory(ramHistory, systemState.ram_percent);
        }
        if (boot.usage) renderUsage(boot.usage);
        applyAppearance(boot.palette || 'blue', boot.theme || 'dark', false);
        if (boot.size_mode) applySizeMode(boot.size_mode);
        if (boot.dock_mode) applyDockMode(boot.dock_mode);
        if (boot.active_widget) applyActiveWidget(boot.active_widget, false);
        if (boot.replace_taskbar !== undefined) applySwitchState(setReplaceTaskbar, boot.replace_taskbar);
        if (boot.intercept_win_key !== undefined) {
          winKeyEnabled = Boolean(boot.intercept_win_key);
          applySwitchState(setInterceptWin, winKeyEnabled);
        }
        if (boot.autostart !== undefined) applySwitchState(setAutostart, boot.autostart);
        if (boot.language) applyLanguage(boot.language, { persist: false });
      } catch (err) {
        showToast(t('toast.initError', { err: String(err) }));
      }
    }

    renderDock();
    renderSystem();
    scheduleHitRectSync(500);

    setInterval(refreshWindows, 1500);
    setInterval(refreshSystem, 2000);
  }

  init();
})();
