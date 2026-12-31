// SPDX-License-Identifier: GPL-3.0-or-later

//! `[cursor]` table schema and defaults.

use serde::{Deserialize, Serialize};

use super::{CursorShape, CursorStyle};

/// Default blink cycle in milliseconds.
pub const DEFAULT_BLINK_PERIOD_MS: u32 = 1000;

/// Cursor shape and blink presentation options.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CursorConfig {
    /// Preferred cursor shape.
    pub shape: CursorShape,
    /// Legacy blink toggle; false forces a steady cursor.
    pub blink: bool,
    /// Blink motion style (`compress` default, `blink`, `steady`, `expand`).
    pub style: CursorStyle,
    /// Blink cycle duration in milliseconds (`200..=5000`).
    pub blink_period_ms: u32,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self {
            shape: CursorShape::Block,
            blink: true,
            style: CursorStyle::Compress,
            blink_period_ms: DEFAULT_BLINK_PERIOD_MS,
        }
    }
}
