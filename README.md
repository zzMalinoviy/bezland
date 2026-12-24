# bezland

**A lightweight Dynamic Island-style desktop companion for Windows 10 and 11.**

[Русская версия](#bezland-на-русском)

> **Status: early development.** The first Windows floating-island behavior is now in place; system integrations and multi-monitor support are still being implemented.

## Download and install

Windows x64 installer builds are published in [GitHub Releases](https://github.com/zzMalinoviy/bezland/releases). Download `bezland-Setup.exe`, run it, and follow the setup wizard. No Rust, Git, or command line is required.

The installer creates a Start Menu shortcut and can optionally create a desktop shortcut. The app can be uninstalled through Windows Settings.

## Principles

- **Lightweight:** no browser runtime or unnecessary background polling.
- **Modular:** features are isolated and can be developed independently.
- **Polished:** minimal visuals, smooth transitions, selectable themes.
- **Windows-first:** target Windows 10 and Windows 11.

## Current foundation

- Rust application with Slint UI.
- Compact, expandable island window with smooth height animation.
- Borderless, always-on-top Windows window, centered at the top of the primary display.
- Header drag gesture using the native Windows window-move interaction.
- Dark, Light, and Glass theme selection.
- Theme persistence in the user's application config directory.
- Windows installer pipeline using Inno Setup and GitHub Actions.

## Planned modules

| Module | Purpose | Status |
|---|---|---|
| Island shell | Floating expandable panel | Prototype |
| Themes | Dark, Light, Glass; more later | Initial |
| Volume | System volume feedback and controls | Planned |
| Music | Windows media sessions | Planned |
| Notifications | Windows notifications | Planned |
| Battery | Battery and power state | Planned |
| Clipboard | Clipboard helper | Planned |
| Settings | User preferences | Initial |

## Build on Windows

Requirements:
- Windows 10 or Windows 11
- Rust stable from [rustup.rs](https://rustup.rs/)
- Visual Studio Build Tools with the **Desktop development with C++** workload

```powershell
git clone https://github.com/zzMalinoviy/bezland.git
cd bezland
cargo run
```

## Layout

```text
bezland/
├── .github/workflows/
│   ├── ci.yml
│   └── release.yml
├── installer/bezland.iss
├── ui/main.slint
├── src/
├── build.rs
└── Cargo.toml
```

## Roadmap

1. Harden native window behavior and add multi-monitor-aware positioning.
2. Add system tray integration and a reliable close/hide workflow.
3. Build the settings window and theme editor.
4. Implement Windows volume and media-session integrations.
5. Add notifications, battery, and clipboard modules.
6. Measure idle CPU/RAM usage and optimize against real measurements.

## Contributing

Issues and pull requests are welcome. Please include Windows version, reproduction steps, and logs in bug reports.

## License

MIT. See [LICENSE](LICENSE).

---

# bezland (на русском)

**Лёгкий настольный Dynamic Island для Windows 10 и Windows 11.**

> **Статус: ранняя разработка.** Базовое поведение плавающего окна Windows уже реализовано; системные интеграции и поддержка нескольких мониторов находятся в разработке.

## Скачать и установить

Готовые установщики для **Windows x64** будут публиковаться в разделе [GitHub Releases](https://github.com/zzMalinoviy/bezland/releases).

1. Скачай файл `bezland-Setup.exe`.
2. Запусти его двойным щелчком.
3. Следуй инструкциям установщика.
4. После установки запусти bezland через меню «Пуск» или ярлык на рабочем столе.

Rust, Git, терминал и ручная сборка не нужны. Установщик создаёт ярлык в меню «Пуск», а ярлык на рабочем столе можно выбрать при установке. Удалить приложение можно через «Параметры Windows → Приложения».

## Что уже заложено

- Приложение на Rust с интерфейсом Slint.
- Компактная раскрывающаяся панель с плавной анимацией высоты.
- Окно без рамки, поверх остальных окон, по центру верхней части основного экрана.
- Перетаскивание панели мышью с использованием штатного механизма Windows.
- Переключение тем Dark, Light и Glass.
- Сохранение выбранной темы в конфигурации пользователя.
- Автоматическая сборка Windows-инсталлятора через GitHub Actions и Inno Setup.

## Планируемые модули

| Модуль | Назначение | Статус |
|---|---|---|
| Island shell | Плавающая раскрывающаяся панель | Прототип |
| Темы | Dark, Light, Glass и новые варианты | Начальная версия |
| Громкость | Отображение и управление громкостью | В планах |
| Музыка | Интеграция с Windows Media Sessions | В планах |
| Уведомления | Уведомления Windows | В планах |
| Батарея | Заряд и состояние питания | В планах |
| Буфер обмена | Быстрые действия с буфером | В планах |
| Настройки | Параметры пользователя | Начальная версия |

## Сборка из исходного кода

Для разработчиков:

```powershell
git clone https://github.com/zzMalinoviy/bezland.git
cd bezland
cargo run
```

Требуются Windows 10/11, стабильный Rust и Visual Studio Build Tools с компонентом «Разработка классических приложений на C++».

## Дорожная карта

1. Улучшить нативное поведение окна и добавить позиционирование с учётом нескольких мониторов.
2. Добавить системный трей и надёжное скрытие/закрытие панели.
3. Создать полноценное окно настроек и редактор тем.
4. Реализовать управление громкостью и интеграцию с медиасессиями Windows.
5. Добавить уведомления, батарею и буфер обмена.
6. Измерить потребление CPU/RAM в простое и оптимизировать по результатам.

## Лицензия

MIT. Подробности — в файле [LICENSE](LICENSE).
