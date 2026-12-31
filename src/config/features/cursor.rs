// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor shape configuration (`[cursor]`).

use serde::{Deserialize, Serialize};

/// Terminal cursor shape choice where the renderer/kernel exposes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorShape {
    /// Filled block cursor (default).
    #[default]
    Block,
    /// Vertical bar cursor.
    Bar,
    /// Underline cursor.
    Underline,
}

impl CursorShape {
    /// Stable lowercase configuration token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Bar => "bar",
            Self::Underline => "underline",
        }
    }
}

/// Cursor shape and blink presentation options.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CursorConfig {
    /// Preferred cursor shape.
    pub shape: CursorShape,
    /// Allow blinking cursor when kernel display mode enables it.
    pub blink: bool,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            shape: CursorShape::Block,
            blink: true,
        }
    }
}
