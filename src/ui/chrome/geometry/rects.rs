// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome rectangle queries and pane insets.

use super::types::ChromeGeometry;
use crate::panes::Rect;

impl ChromeGeometry {
    /// Total chrome height above terminal content.
    #[must_use]
    pub const fn top_height(&self) -> u32 {
        self.menu_bar_height
            .saturating_add(self.titlebar_height)
            .saturating_add(self.tab_bar_height)
    }

    /// Menu bar rectangle at the very top (empty when detached).
    #[must_use]
    pub fn menu_bar_rect(&self, width: u32, height: u32) -> Rect {
        let h = self.menu_bar_height.min(height);
        Rect::new(0, 0, width, h)
    }

    /// Client-side titlebar rectangle, empty when not drawn.
    #[must_use]
    pub fn titlebar_rect(&self, width: u32, height: u32) -> Rect {
        let y = self.menu_bar_height.min(height);
        let h = self.titlebar_height.min(height.saturating_sub(y));
        Rect::new(0, y, width, h)
    }

    /// Tab strip rectangle below the menu bar and titlebar (height may be 0).
    #[must_use]
    pub fn tab_bar_rect(&self, width: u32, height: u32) -> Rect {
        let y = self
            .menu_bar_height
            .saturating_add(self.titlebar_height)
            .min(height);
        let h = self.tab_bar_height.min(height.saturating_sub(y));
        Rect::new(0, y, width, h)
    }

    /// Bottom status bar rectangle (empty when detached).
    #[must_use]
    pub fn status_bar_rect(&self, width: u32, height: u32) -> Rect {
        let h = self.status_bar_height.min(height);
        Rect::new(0, height.saturating_sub(h), width, h)
    }

    /// Left sidebar rectangle between top chrome and status bar.
    #[must_use]
    pub fn sidebar_rect(&self, width: u32, height: u32) -> Rect {
        let y = self.top_height().min(height);
        let bottom = height.saturating_sub(self.status_bar_height.min(height));
        let h = bottom.saturating_sub(y);
        let w = self.sidebar_width.min(width);
        Rect::new(0, y, w, h)
    }

    /// Content area below top chrome, right of the sidebar and above status.
    #[must_use]
    pub fn content_rect(&self, width: u32, height: u32) -> Rect {
        let x = self.sidebar_width.min(width);
        let y = self.top_height().min(height.saturating_sub(1));
        let bottom = height.saturating_sub(self.status_bar_height);
        let avail_w = width.saturating_sub(x).max(1);
        let avail_h = bottom.saturating_sub(y).max(1);
        Rect::new(x, y, avail_w, avail_h)
    }

    /// Insets a pane's outer layout rect by gap + border for its inner terminal.
    #[must_use]
    pub fn pane_inner_rect(&self, outer: Rect, active: bool) -> Rect {
        let border = if active && self.focus_ring {
            self.focus_border
        } else {
            self.pane_border
        };
        let inset = self.pane_gap.saturating_add(border);
        let x = outer.x.saturating_add(inset);
        let y = outer.y.saturating_add(inset);
        let w = outer.width.saturating_sub(inset.saturating_mul(2)).max(1);
        let h = outer.height.saturating_sub(inset.saturating_mul(2)).max(1);
        Rect::new(x, y, w, h)
    }

    /// Border thickness for a pane.
    #[must_use]
    pub const fn border_for(&self, active: bool) -> u32 {
        if active && self.focus_ring {
            self.focus_border
        } else {
            self.pane_border
        }
    }
}
