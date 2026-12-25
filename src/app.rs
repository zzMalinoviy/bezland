use crate::{settings::Settings, theme::Theme};
use slint::ComponentHandle;
use std::{cell::RefCell, rc::Rc};

slint::include_modules!();

pub struct Application {
    window: MainWindow,
    settings_window: SettingsWindow,
}

impl Application {
    pub fn new() -> Result<Self, slint::PlatformError> {
        let settings = Rc::new(RefCell::new(Settings::load()));
        let window = MainWindow::new()?;
        let settings_window = SettingsWindow::new()?;

        window.set_theme_index(settings.borrow().theme.index() as i32);
        settings_window.set_theme_index(settings.borrow().theme.index() as i32);
        settings_window.set_always_on_top(settings.borrow().always_on_top);

        {
            let weak = window.as_weak();
            window.on_toggle_expanded(move || {
                if let Some(window) = weak.upgrade() {
                    window.set_expanded(!window.get_expanded());
                }
            });
        }

        {
            let weak = settings_window.as_weak();
            window.on_open_settings(move || {
                if let Some(settings_window) = weak.upgrade() {
                    let _ = settings_window.show();
                }
            });
        }

        {
            let main_weak = window.as_weak();
            let settings_weak = settings_window.as_weak();
            let settings = Rc::clone(&settings);
            settings_window.on_theme_changed(move |index| {
                let theme = Theme::from_index(index as usize);
                if let Some(window) = main_weak.upgrade() {
                    window.set_theme_index(theme.index() as i32);
                }
                if let Some(settings_window) = settings_weak.upgrade() {
                    settings_window.set_theme_index(theme.index() as i32);
                }
                let mut current = settings.borrow_mut();
                current.theme = theme;
                current.save();
                tracing::info!(theme = theme.label(), "Theme changed in settings");
            });
        }

        {
            let settings = Rc::clone(&settings);
            let settings_weak = settings_window.as_weak();
            settings_window.on_always_on_top_changed(move |enabled| {
                {
                    let mut current = settings.borrow_mut();
                    current.always_on_top = enabled;
                    current.save();
                }
                #[cfg(target_os = "windows")]
                crate::platform::windows::set_always_on_top(enabled);
                if let Some(settings_window) = settings_weak.upgrade() {
                    settings_window.set_always_on_top(enabled);
                }
                tracing::info!(enabled, "Always-on-top preference changed");
            });
        }

        {
            let weak = settings_window.as_weak();
            settings_window.on_close_requested(move || {
                if let Some(settings_window) = weak.upgrade() {
                    let _ = settings_window.hide();
                }
            });
        }

        #[cfg(target_os = "windows")]
        window.on_start_drag(crate::platform::windows::start_drag);

        Ok(Self {\n            window,\n            settings_window,\n        })
    }

    pub fn run(self) -> Result<(), slint::PlatformError> {
        let _settings_window = self.settings_window;
        #[cfg(target_os = "windows")]
        {
            let settings = Settings::load();
            let always_on_top = settings.always_on_top;
            slint::Timer::single_shot(std::time::Duration::from_millis(150), move || {
                crate::platform::windows::configure_window(always_on_top);
            });
        }

        self.window.run()
    }
}
