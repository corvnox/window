// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor blink animation styles.

use serde::{Deserialize, Serialize};

/// Cursor blink motion: smooth pulse by default, plus classic and static modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorStyle {
    /// Smooth compression/expansion pulse inside the cell (default).
    #[default]
    Compress,
    /// Classic on/off blink.
    Blink,
    /// No animation; cursor stays full size.
    Steady,
    /// Inverse smooth pulse: small to full.
    Expand,
}

impl CursorStyle {
    /// Stable lowercase configuration token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compress => "compress",
            Self::Blink => "blink",
            Self::Steady => "steady",
            Self::Expand => "expand",
        }
    }
}
