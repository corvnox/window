// SPDX-License-Identifier: GPL-3.0-or-later

//! Transparency preference and fallback schema (`[ui.window.transparency]`).

use serde::{Deserialize, Serialize};

use super::background::BackgroundMode;

/// Fallback behavior when reduced transparency is requested.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransparencyFallback {
    /// Fall back to an opaque solid background.
    #[default]
    Solid,
    /// Fall back to a dimmed background.
    Dim,
    /// Do not draw a fallback background.
    None,
}

impl TransparencyFallback {
    /// Every fallback in display order.
    pub const ALL: [Self; 3] = [Self::Solid, Self::Dim, Self::None];

    /// Stable lowercase token used in configuration and settings UI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Dim => "dim",
            Self::None => "none",
        }
    }
}

/// Transparency policy (`[ui.window.transparency]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TransparencyConfig {
    /// Honor the platform reduced-transparency preference.
    pub respect_reduced_transparency: bool,
    /// Fallback applied when transparency is reduced.
    pub fallback: TransparencyFallback,
    /// Optional preferred background mode override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefer: Option<BackgroundMode>,
}

impl Default for TransparencyConfig {
    fn default() -> Self {
        Self {
            respect_reduced_transparency: true,
            fallback: TransparencyFallback::Solid,
            prefer: None,
        }
    }
}
