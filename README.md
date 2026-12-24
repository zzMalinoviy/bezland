# bezland

**A lightweight Dynamic Island-style desktop companion for Windows 10 and 11.**

[Русская версия](#bezland-на-русском)

> **Status: early development.** The current repository contains the first Rust + Slint application scaffold. Windows integrations and production-ready floating-window behavior are still being implemented.

## Principles

- **Lightweight:** no browser runtime or unnecessary background polling.
- **Modular:** features are isolated and can be developed independently.
- **Polished:** minimal visuals, smooth transitions, selectable themes.
- **Windows-first:** target Windows 10 and Windows 11.

## Current foundation

- Rust application with Slint UI.
- Expandable island prototype.
- Dark, Light, and Glass theme selection.
- Theme persistence in the user's application config directory.
- Separated app, settings, theme, module, and platform layers.
- Windows GitHub Actions CI for formatting and compilation checks.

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

Verify locally:

```powershell
cargo fmt --all -- --check
cargo check --all-targets
```

## Layout

```text
bezland/
├── .github/workflows/ci.yml
├── ui/main.slint
├── src/
│   ├── app.rs
│   ├── main.rs
│   ├── settings.rs
│   ├── theme.rs
│   ├── modules/
│   └── platform/windows/
├── build.rs
├── Cargo.toml
└── README.md
```

## Roadmap

1. Stabilize frameless, always-on-top window behavior and positioning.
2. Add dragging, multi-monitor support, and system tray integration.
3. Build the settings window and theme editor.
4. Implement Windows volume and media-session integrations.
5. Add notifications, battery, and clipboard modules.
6. Measure idle CPU/RAM usage and optimize against real measurements.
7. Publish reproducible Windows release builds.

## Contributing

Issues and pull requests are welcome. Please include Windows version, reproduction steps, and logs in bug reports.

## License

MIT. See [LICENSE](LICENSE).

---

# bezland (на русском)

**Лёгкий настольный Dynamic Island для Windows 10 и Windows 11.**

> **Статус: ранняя разработка.** Сейчас в репозитории находится первый каркас приложения на Rust и Slint. Интеграции с Windows и полноценное поведение плавающего окна ещё разрабатываются.

## Принципы

- **Лёгкость:** без браузерного движка и ненужной фоновой нагрузки.
- **Модульность:** функции изолированы и развиваются независимо.
- **Внешний вид:** минимализм, плавные переходы и переключаемые темы.
- **Windows-first:** поддержка Windows 10 и Windows 11.

## Что уже заложено

- Приложение на Rust с интерфейсом Slint.
- Прототип раскрывающейся панели.
- Переключение тем Dark, Light и Glass.
- Сохранение выбранной темы в конфигурации пользователя.
- Разделение приложения, настроек, тем, модулей и платформенного слоя.
- GitHub Actions для проверки форматирования и компиляции под Windows.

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

## Сборка на Windows

Требования:
- Windows 10 или Windows 11
- Стабильный Rust с [rustup.rs](https://rustup.rs/)
- Visual Studio Build Tools с компонентом **Разработка классических приложений на C++**

```powershell
git clone https://github.com/zzMalinoviy/bezland.git
cd bezland
cargo run
```

Локальная проверка:

```powershell
cargo fmt --all -- --check
cargo check --all-targets
```

## Дорожная карта

1. Довести поведение окна без рамки, поверх остальных окон и позиционирование.
2. Добавить перетаскивание, поддержку нескольких мониторов и системный трей.
3. Создать полноценное окно настроек и редактор тем.
4. Реализовать управление громкостью и интеграцию с медиасессиями Windows.
5. Добавить уведомления, батарею и буфер обмена.
6. Измерить потребление CPU/RAM в простое и оптимизировать по результатам.
7. Подготовить воспроизводимые сборки Windows для GitHub Releases.

## Участие в разработке

Предложения и pull request приветствуются. В отчётах об ошибках указывайте версию Windows, шаги воспроизведения и логи.

## Лицензия

MIT. Подробности — в файле [LICENSE](LICENSE).
