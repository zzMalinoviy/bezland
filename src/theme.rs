use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Dark,
    Light,
    Glass,
}

impl Theme {
    pub const fn index(self) -> usize {
        match self {
            Self::Dark => 0,
            Self::Light => 1,
            Self::Glass => 2,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index % 3 {
            0 => Self::Dark,
            1 => Self::Light,
            _ => Self::Glass,
        }
    }

    pub const fn next(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Glass => "glass",
        }
    }
}
