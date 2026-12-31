// SPDX-License-Identifier: GPL-3.0-or-later

//! Window decoration strategy.

use serde::{Deserialize, Serialize};

/// Window decoration strategy.
///
/// - `native`: ask the compositor for server-side decorations and draw no
///   titlebar.
/// - `custom`: request no decorations and draw a client-side titlebar strip
///   with minimize, maximize and close hit targets.
/// - `hidden`: request no decorations and draw neither titlebar nor native
///   frame; the tab strip starts at the top edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitlebarMode {
    /// Compositor-provided decorations.
    #[default]
    Native,
    /// Built-in client-side titlebar strip.
    Custom,
    /// No titlebar and no decorations.
    Hidden,
}

impl TitlebarMode {
    /// Every mode in settings display order.
    pub const ALL: [Self; 3] = [Self::Native, Self::Custom, Self::Hidden];

    /// Stable lowercase token used in configuration and settings UI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Custom => "custom",
            Self::Hidden => "hidden",
        }
    }

    /// Next mode, wrapping from [`Self::Hidden`] to [`Self::Native`].
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Native => Self::Custom,
            Self::Custom => Self::Hidden,
            Self::Hidden => Self::Native,
        }
    }

    /// Previous mode, wrapping from [`Self::Native`] to [`Self::Hidden`].
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            Self::Native => Self::Hidden,
            Self::Custom => Self::Native,
            Self::Hidden => Self::Custom,
        }
    }

    /// Whether the host draws its own titlebar strip.
    #[must_use]
    pub const fn is_custom(self) -> bool {
        matches!(self, Self::Custom)
    }
}

impl std::fmt::Display for TitlebarMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
