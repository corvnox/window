// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility rectangle in window pixels.

/// Rectangle in non-negative window pixels, with the origin at the top-left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct A11yRect {
    /// Left edge in pixels.
    pub x: u32,
    /// Top edge in pixels.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl A11yRect {
    /// Creates a rectangle from position and size in pixels.
    #[must_use]
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Right edge (`x + width`, saturating).
    #[must_use]
    pub const fn right(&self) -> u32 {
        self.x.saturating_add(self.width)
    }

    /// Bottom edge (`y + height`, saturating).
    #[must_use]
    pub const fn bottom(&self) -> u32 {
        self.y.saturating_add(self.height)
    }
}

impl From<crate::panes::Rect> for A11yRect {
    fn from(rect: crate::panes::Rect) -> Self {
        Self::new(rect.x, rect.y, rect.width, rect.height)
    }
}
