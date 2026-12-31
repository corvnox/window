// SPDX-License-Identifier: GPL-3.0-or-later

//! Window background compositing mode (`[ui.window].background`).

use serde::{Deserialize, Serialize};

/// Window background compositing mode (`[ui.window].background`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundMode {
    /// Opaque theme background.
    #[default]
    Solid,
    /// Fully transparent background layer.
    Transparent,
    /// Compositor blur behind the window.
    Blur,
    /// Acrylic material where supported.
    Acrylic,
    /// Mica material where supported.
    Mica,
    /// Vibrancy material where supported.
    Vibrancy,
}

impl BackgroundMode {
    /// Every mode in display order.
    pub const ALL: [Self; 6] = [
        Self::Solid,
        Self::Transparent,
        Self::Blur,
        Self::Acrylic,
        Self::Mica,
        Self::Vibrancy,
    ];

    /// Stable lowercase token used in configuration and settings UI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Transparent => "transparent",
            Self::Blur => "blur",
            Self::Acrylic => "acrylic",
            Self::Mica => "mica",
            Self::Vibrancy => "vibrancy",
        }
    }
}
