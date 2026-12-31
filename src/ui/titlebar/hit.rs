// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar hit-test result.

use super::buttons::TitlebarButton;

/// Result of hit-testing a point inside the custom titlebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitlebarHit {
    /// Point is on the draggable title area.
    Drag,
    /// Point is on a window control button.
    Button(TitlebarButton),
    /// Point is outside the titlebar strip.
    Outside,
}
