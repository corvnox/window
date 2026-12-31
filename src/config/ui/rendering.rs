// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal rendering glyph capability toggles (`[ui.rendering]`).

use serde::{Deserialize, Serialize};

/// Terminal rendering glyph capability toggles (`[ui.rendering]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RenderingConfig {
    /// Prefer font glyphs over geometric sprites for box/block/braille ranges.
    pub prefer_font: bool,
    /// Render Unicode box-drawing characters.
    pub box_drawing: bool,
    /// Render Unicode block elements.
    pub block_elements: bool,
    /// Render Braille patterns.
    pub braille: bool,
}

impl Default for RenderingConfig {
    fn default() -> Self {
        Self {
            prefer_font: false,
            box_drawing: true,
            block_elements: true,
            braille: true,
        }
    }
}
