// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor shape choices.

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
