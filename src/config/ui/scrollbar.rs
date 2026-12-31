// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollbar mode and geometry schema (`[ui.scrollbar]`).

use serde::{Deserialize, Serialize};

/// UI chrome dimensions in logical pixels (scaled by window DPI).
/// Scrollbar presentation style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrollbarMode {
    /// No visible scrollbar; wheel/touchpad scrolling still works.
    Hidden,
    /// Minimal thin accent line with a wider invisible drag target (default).
    #[default]
    Line,
    /// Track plus thumb bar with the configured bar width.
    Bar,
}

impl ScrollbarMode {
    /// Every mode in settings/cycling order.
    pub const ALL: [Self; 3] = [Self::Hidden, Self::Line, Self::Bar];

    /// Stable lowercase token used in configuration and settings UI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hidden => "hidden",
            Self::Line => "line",
            Self::Bar => "bar",
        }
    }

    /// Next preset in cycle order.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Hidden => Self::Line,
            Self::Line => Self::Bar,
            Self::Bar => Self::Hidden,
        }
    }

    /// Previous preset in cycle order.
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            Self::Hidden => Self::Bar,
            Self::Line => Self::Hidden,
            Self::Bar => Self::Line,
        }
    }
}

/// Scrollbar presentation geometry (`[ui.scrollbar]`).
///
/// Colors are derived from the active theme (`background` and `focus` accent),
/// so skins/theme presets keep styling the bar. Defaults to the minimal line
/// style; `mode = "hidden"` removes the bar while keeping natural wheel and
/// touchpad scrolling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScrollbarConfig {
    /// Presentation mode: `hidden`, `line` (default) or `bar`.
    pub mode: ScrollbarMode,
    /// Logical thickness of the `line` thumb/rail (`1..=16`).
    pub line_width: u32,
    /// Logical thickness of the `bar` track/thumb (`3..=64`).
    pub bar_width: u32,
    /// Logical gap between the bar and the pane right edge (`0..=64`).
    pub margin: u32,
    /// Logical minimum thumb length (`4..=256`).
    pub min_thumb: u32,
}

impl Default for ScrollbarConfig {
    fn default() -> Self {
        Self {
            mode: ScrollbarMode::Line,
            line_width: 2,
            bar_width: 12,
            margin: 2,
            min_thumb: 24,
        }
    }
}
