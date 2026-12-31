// SPDX-License-Identifier: GPL-3.0-or-later

//! Zoom state transitions and visible rectangle selection.

use super::super::layout::{PaneError, PaneId, PaneLayout};
use super::rect::Rect;

impl PaneLayout {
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
