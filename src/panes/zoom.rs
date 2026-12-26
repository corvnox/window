// SPDX-License-Identifier: GPL-3.0-or-later

//! Zoom state and pane rectangle geometry.

use super::layout::{Axis, LayoutNode, PaneError, PaneId, PaneLayout};

/// Smallest pane width honored by [`PaneLayout::rects`].
pub const MIN_PANE_WIDTH: u32 = 1;
/// Smallest pane height honored by [`PaneLayout::rects`].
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

impl PaneLayout {
    /// Computes pixel rectangles for all panes (1-pixel minimum extents).
    pub fn rects(&self, width: u32, height: u32) -> Vec<(PaneId, Rect)> {
        self.rects_with_minimums(width, height, MIN_PANE_WIDTH, MIN_PANE_HEIGHT)
    }
    /// Computes pixel rectangles honoring minimum pane extents.
    ///
    /// Children never overlap and their areas sum to the parent area. When a
    /// container cannot give both children the minimum, it splits evenly.
    pub fn rects_with_minimums(
        &self,
        width: u32,
        height: u32,
        min_width: u32,
        min_height: u32,
    ) -> Vec<(PaneId, Rect)> {
        let mut out = Vec::new();
        let root = Rect::new(0, 0, width, height);
        collect_rects(&self.root, root, min_width, min_height, &mut out);
        out
    }
    /// Returns the current zoomed pane, if any.
    pub const fn zoom(&self) -> Option<PaneId> {
        self.zoom
    }
    /// Whether a pane is zoomed.
    pub const fn is_zoomed(&self) -> bool {
        self.zoom.is_some()
    }
    /// Toggles zoom on the active pane, returning the new zoom state.
    ///
    /// If another pane was zoomed, zoom switches to the active pane.
    pub fn toggle_zoom(&mut self) -> Option<PaneId> {
        self.zoom = (self.zoom != Some(self.active)).then_some(self.active);
        self.zoom
    }
    /// Zooms the active pane and returns its id.
    pub fn zoom_active(&mut self) -> PaneId {
        self.zoom = Some(self.active);
        self.active
    }
    /// Sets or clears the zoomed pane, validating membership.
    pub fn set_zoom(&mut self, pane: Option<PaneId>) -> Result<Option<PaneId>, PaneError> {
        if let Some(pane) = pane
            && !self.contains(pane)
        {
            return Err(PaneError::PaneNotFound(pane));
        }
        self.zoom = pane;
        Ok(self.zoom)
    }
    /// Clears zoom state.
    pub fn clear_zoom(&mut self) {
        self.zoom = None;
    }
    /// Rectangles to draw: only the zoomed pane full-size, else all panes.
    pub fn visible_rects(&self, width: u32, height: u32) -> Vec<(PaneId, Rect)> {
        if let Some(pane) = self.zoom {
            vec![(pane, Rect::new(0, 0, width, height))]
        } else {
            self.rects(width, height)
        }
    }
}

fn collect_rects(
    node: &LayoutNode,
    rect: Rect,
    min_width: u32,
    min_height: u32,
    out: &mut Vec<(PaneId, Rect)>,
) {
    match node {
        LayoutNode::Leaf(pane) => out.push((*pane, rect)),
        LayoutNode::Split {
            axis,
            ratio,
            first,
            second,
        } => {
            let (a, b) = split_rect(rect, *axis, *ratio, min_width, min_height);
            collect_rects(first, a, min_width, min_height, out);
            collect_rects(second, b, min_width, min_height, out);
        }
    }
}

fn split_rect(rect: Rect, axis: Axis, ratio: f32, min_width: u32, min_height: u32) -> (Rect, Rect) {
    let horizontal = axis == Axis::Horizontal;
    let (extent, min) = if horizontal {
        (rect.width, min_width)
    } else {
        (rect.height, min_height)
    };
    let split = split_extent(extent, ratio, min);
    if horizontal {
        let x = rect.x.saturating_add(split);
        let first = Rect::new(rect.x, rect.y, split, rect.height);
        let second = Rect::new(x, rect.y, rect.width - split, rect.height);
        (first, second)
    } else {
        let y = rect.y.saturating_add(split);
        let first = Rect::new(rect.x, rect.y, rect.width, split);
        let second = Rect::new(rect.x, y, rect.width, rect.height - split);
        (first, second)
    }
}

fn split_extent(extent: u32, ratio: f32, min: u32) -> u32 {
    if extent == 0 {
        return 0;
    }
    let half = extent / 2;
    let min = min.min(half);
    let max = extent - min;
    let ideal = f64::from(extent) * f64::from(ratio);
    let ideal = if ideal.is_finite() {
        ideal.round() as u32
    } else {
        half
    };
    ideal.clamp(min, max)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_toggles_switches_and_clears() {
        let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
        let mut layout = PaneLayout::new(a);
        layout.split(a, b, Axis::Horizontal, 0.5).expect("split");
        assert_eq!(layout.zoom(), None);
        assert!(!layout.is_zoomed());
        assert_eq!(layout.toggle_zoom(), Some(a));
        assert!(layout.is_zoomed());
        assert_eq!(layout.toggle_zoom(), None);
        assert_eq!(layout.zoom_active(), a);
        layout.set_active(b).expect("active");
        assert_eq!(layout.toggle_zoom(), Some(b));
        layout.clear_zoom();
        layout.set_zoom(Some(b)).expect("zoom");
        layout.split(b, c, Axis::Vertical, 0.5).expect("split");
        assert_eq!(layout.zoom(), None);
        layout.set_zoom(Some(c)).expect("zoom");
        assert_eq!(layout.close(c), Some(b));
        assert_eq!(layout.zoom(), None);
        let missing = layout.set_zoom(Some(PaneId::new(9)));
        assert_eq!(missing, Err(PaneError::PaneNotFound(PaneId::new(9))));
        assert_eq!(layout.visible_rects(80, 20), layout.rects(80, 20));
    }

    #[test]
    fn rect_contains_half_open_points() {
        let rect = Rect::new(10, 20, 30, 40);
        assert!(rect.contains_point(10.0, 20.0));
        assert!(rect.contains_point(39.9, 59.9));
        assert!(!rect.contains_point(40.0, 20.0));
        assert!(!rect.contains_point(10.0, 60.0));
        assert!(!rect.contains_point(9.99, 20.0));
        assert!(!rect.contains_point(f64::NAN, 20.0));
        assert!(!Rect::new(0, 0, 0, 10).contains_point(0.0, 0.0));
    }
}
