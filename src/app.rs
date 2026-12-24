use crate::{settings::Settings, theme::Theme};
use slint::ComponentHandle;
use std::{cell::RefCell, rc::Rc};

slint::include_modules!();

pub struct Application {
    window: MainWindow,
}

impl Application {
    pub fn new() -> Result<Self, slint::PlatformError> {
        let settings = Rc::new(RefCell::new(Settings::load()));
        let window = MainWindow::new()?;

        window.set_theme_index(settings.borrow().theme.index() as i32);

        {
            let weak = window.as_weak();
            window.on_toggle_expanded(move || {
                if let Some(window) = weak.upgrade() {
                    window.set_expanded(!window.get_expanded());
                }
            });
        }

        {
            let weak = window.as_weak();
            let settings = Rc::clone(&settings);
            window.on_next_theme(move || {
                if let Some(window) = weak.upgrade() {
                    let next = Theme::from_index(window.get_theme_index() as usize).next();
                    window.set_theme_index(next.index() as i32);
                    let mut current = settings.borrow_mut();
                    current.theme = next;
                    current.save();
                    tracing::info!(theme = next.label(), "Theme changed");
                }
            });
        }

        #[cfg(target_os = "windows")]
        window.on_start_drag(crate::platform::windows::start_drag);

        Ok(Self { window })
    }

    pub fn run(self) -> Result<(), slint::PlatformError> {
        #[cfg(target_os = "windows")]
        slint::Timer::single_shot(std::time::Duration::from_millis(150), || {
            crate::platform::windows::configure_window();
        });

        self.window.run()
    }
}
