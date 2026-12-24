#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod modules;
mod platform;
mod settings;
mod theme;

use app::Application;
use tracing_subscriber::EnvFilter;

fn main() -> Result<(), slint::PlatformError> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    tracing::info!("Starting bezland");
    Application::new()?.run()
}
