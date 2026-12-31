// SPDX-License-Identifier: GPL-3.0-or-later

//! Selection highlight colors.

use corvnox_render::Rgb8;

/// Background and foreground colors applied to selected cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionColors {
    /// Fill color for selected cell backgrounds.
    pub background: Rgb8,
    /// Color for selected glyph pixels.
    pub foreground: Rgb8,
}
