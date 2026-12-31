// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu theme colors.

use crate::ui::Color;

/// Theme colors used to paint a context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextMenuColors {
    /// Panel background.
    pub panel: Color,
    /// Enabled label color.
    pub foreground: Color,
    /// Disabled label color.
    pub muted: Color,
    /// Hover/selection accent.
    pub accent: Color,
    /// Panel shadow.
    pub shadow: Color,
    /// Panel border.
    pub border: Color,
}
