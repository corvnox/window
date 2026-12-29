// SPDX-License-Identifier: GPL-3.0-or-later

//! Physical-pixel destination rectangle for a pane surface.
//!
//! Responsibility: place a pre-rendered pane surface 1:1 in window pixels,
//! clamping to the pane inner rectangle when the surface is larger.
//! Non-goal: scaling, centering or painting the leftover background.

use crate::panes::Rect;

/// Destination rectangle for a pane surface inside its inner rectangle.
///
/// The surface keeps its native pixel size so glyph columns and rows map
/// exactly to device pixels. Any area of `inner` beyond the surface stays
/// untouched (window background). If `surface` is larger than `inner`, the
/// result is clamped so it never exceeds `inner`.
#[must_use]
pub(super) fn pane_frame(inner: Rect, surface_width: u32, surface_height: u32) -> Rect {
    Rect::new(
        inner.x,
        inner.y,
        surface_width.min(inner.width),
        surface_height.min(inner.height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destination_matches_surface_size_one_to_one() {
        let inner = Rect::new(10, 20, 205, 133);
        let frame = pane_frame(inner, 192, 120);
        assert_eq!(frame, Rect::new(10, 20, 192, 120));
    }

    #[test]
    fn destination_never_exceeds_inner_rect() {
        let inner = Rect::new(5, 7, 100, 50);
        let frame = pane_frame(inner, 140, 80);
        assert_eq!(frame, Rect::new(5, 7, 100, 50));
        assert!(frame.x >= inner.x && frame.y >= inner.y);
        assert!(frame.width <= inner.width && frame.height <= inner.height);
    }

    #[test]
    fn zero_size_surface_and_inner_are_handled() {
        let inner = Rect::new(3, 4, 40, 30);
        assert_eq!(pane_frame(inner, 0, 0), Rect::new(3, 4, 0, 0));
        let empty = Rect::new(3, 4, 0, 0);
        assert_eq!(pane_frame(empty, 40, 30), Rect::new(3, 4, 0, 0));
    }
}
