// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip overflow scroll window and quick selector geometry.

use crate::panes::Rect;

/// Visible tab window for an overflowing strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabOverflow {
    /// Horizontal scroll offset in pixels.
    pub scroll: u32,
    /// Total content width in pixels.
    pub content_width: u32,
    /// Visible viewport width in pixels.
    pub viewport_width: u32,
    /// Slot width per tab in pixels.
    pub slot_width: u32,
}

impl TabOverflow {
    /// Clamps `scroll` to the valid scroll range.
    #[must_use]
    pub fn clamp_scroll(self, scroll: u32) -> u32 {
        scroll.min(self.max_scroll())
    }

    /// Maximum horizontal scroll offset.
    #[must_use]
    pub fn max_scroll(self) -> u32 {
        self.content_width.saturating_sub(self.viewport_width)
    }

    /// Horizontal offset of tab `index` relative to the viewport.
    #[must_use]
    pub fn tab_x(self, index: usize) -> Option<i32> {
        let start = (index as u64) * u64::from(self.slot_width);
        if start >= u64::from(self.content_width) {
            return None;
        }
        Some(start as i32 - self.scroll as i32)
    }

    /// Tab index under viewport x coordinate, ignoring clipped tabs.
    #[must_use]
    pub fn hit(self, x: f64, viewport_x: u32) -> Option<usize> {
        if self.slot_width == 0 || x < f64::from(viewport_x) {
            return None;
        }
        let local = (x - f64::from(viewport_x)) as u64 + u64::from(self.scroll);
        let index = (local / u64::from(self.slot_width)) as usize;
        let start = (index as u64) * u64::from(self.slot_width);
        (start < u64::from(self.content_width)).then_some(index)
    }
}

/// Quick selector anchoring rectangle and hit geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickSelectorHit {
    /// Panel rectangle.
    pub panel: Rect,
    /// Row height.
    pub row_height: u32,
    /// Number of visible rows.
    pub visible_rows: usize,
}

/// Computes the quick selector panel and hit test for a row or close button.
#[must_use]
pub fn quick_selector_layout(
    anchor: Rect,
    window: (u32, u32),
    count: usize,
) -> Option<(QuickSelectorHit, usize)> {
    if count == 0 || window.0 == 0 || window.1 == 0 {
        return None;
    }
    let visible_rows = count.min(8);
    let row_height = 28;
    let width = anchor.width.max(160).min(window.0);
    let height = (visible_rows as u32)
        .saturating_mul(row_height)
        .min(window.1);
    let x = anchor.x.min(window.0.saturating_sub(width));
    let max_y = window.1.saturating_sub(height);
    let y = anchor.y.saturating_add(anchor.height).min(max_y);
    Some((
        QuickSelectorHit {
            panel: Rect::new(x, y, width, height),
            row_height,
            visible_rows,
        },
        visible_rows,
    ))
}
