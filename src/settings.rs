use crate::theme::Theme;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub always_on_top: bool,
    // Kept for forward compatibility with settings created by earlier builds.
    pub launch_at_startup: bool,
    pub show_on_all_desktops: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            always_on_top: true,
            launch_at_startup: false,
            show_on_all_desktops: true,
        }
    }
}

impl Settings {
    fn file_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "bezland", "bezland")
            .map(|dirs| dirs.config_dir().join("settings.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::file_path() else {
            return Self::default();
        };

        match fs::read_to_string(path) {
            Ok(contents) => serde_json::from_str(&contents).unwrap_or_else(|error| {
                tracing::warn!(%error, "Could not parse settings; using defaults");
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::file_path() else {
            tracing::warn!("Could not resolve the settings directory");
            return;
        };

        if let Some(parent) = path.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                tracing::warn!(%error, "Could not create settings directory");
                return;
            }
        }

        match serde_json::to_string_pretty(self) {
            Ok(contents) => {
                if let Err(error) = fs::write(path, contents) {
                    tracing::warn!(%error, "Could not save settings");
                }
            }
            Err(error) => tracing::warn!(%error, "Could not serialize settings"),
        }
    }
}
