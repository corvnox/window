// SPDX-License-Identifier: GPL-3.0-or-later

//! Pixel rectangle type and minimum pane extents.

/// Smallest pane width honored by [`PaneLayout::rects`].
///
/// [`PaneLayout::rects`]: crate::panes::PaneLayout::rects
pub const MIN_PANE_WIDTH: u32 = 1;
/// Smallest pane height honored by [`PaneLayout::rects`].
///
/// [`PaneLayout::rects`]: crate::panes::PaneLayout::rects
pub const MIN_PANE_HEIGHT: u32 = 1;

/// Pixel rectangle occupied by a pane inside the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    /// Left offset in pixels.
    pub x: u32,
    /// Top offset in pixels.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}
impl Rect {
    /// Creates a rectangle from position and size in pixels.
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Whether a window-space point lies inside this half-open rectangle.
    ///
    /// Non-finite coordinates and empty rectangles always return `false`.
    #[must_use]
    pub fn contains_point(&self, px: f64, py: f64) -> bool {
        if !px.is_finite() || !py.is_finite() || self.width == 0 || self.height == 0 {
            return false;
        }
        let x = f64::from(self.x);
        let y = f64::from(self.y);
        px >= x && py >= y && px < x + f64::from(self.width) && py < y + f64::from(self.height)
    }
}
