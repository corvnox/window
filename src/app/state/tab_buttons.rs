// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse handling for the tab strip, its close buttons and the new-tab button.

use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};

use crate::error::WindowError;
use crate::input::Action;
use crate::ui::{TabBarGeometry, TabBarHit, TabBarLayoutSpec, layout_tab_bar};

use super::AppState;

impl AppState {
    /// Shared tab strip geometry matching what `paint_tab_bar` draws.
    fn tab_bar_geometry(&self) -> Option<TabBarGeometry> {
        if self.chrome.tab_bar_height == 0 {
            return None;
        }
        let size = self.window.inner_size();
        let bar = self.chrome.tab_bar_rect(size.width, size.height);
        if bar.width == 0 || bar.height == 0 {
            return None;
        }
        Some(layout_tab_bar(&TabBarLayoutSpec {
            bar,
            count: self.tabs.len(),
            active: self.active,
            max_tab_width: self.config.ui.tab_width,
            tabs: self.config.ui.tabs.clone(),
            tab_spec: self.chrome.skin.tabs,
            indicator_override: self.chrome.tab_indicator,
            scale: self.scale as f32,
            font_height: self.ui_tabs.height(),
        }))
    }

    /// Whether `position` lies on the tab strip rectangle.
    #[must_use]
    pub(crate) fn tab_bar_contains(&self, position: PhysicalPosition<f64>) -> bool {
        if self.chrome.tab_bar_height == 0 {
            return false;
        }
        let size = self.window.inner_size();
        self.chrome
            .tab_bar_rect(size.width, size.height)
            .contains_point(position.x, position.y)
    }

    /// Handles a mouse button event over the tab strip.
    ///
    /// Left presses trigger the new-tab button, a tab close button or tab
    /// activation. Any event inside the visible strip is consumed so terminal
    /// mouse reporting never sees tab strip clicks.
    pub(crate) fn handle_tab_bar_mouse(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) -> Result<bool, WindowError> {
        if self.chrome.tab_bar_height == 0 {
            return Ok(false);
        }
        let Some(geometry) = self.tab_bar_geometry() else {
            return Ok(false);
        };
        let position = self.cursor;
        if !geometry.bar.contains_point(position.x, position.y) {
            return Ok(false);
        }
        if button != MouseButton::Left || state != ElementState::Pressed {
            return Ok(true);
        }
        match geometry.hit(position.x, position.y) {
            Some(TabBarHit::NewTab) => {
                self.apply_action(Action::NewTab)?;
                self.dirty = true;
            }
            Some(TabBarHit::Close(index)) => self.close_tab_at(index),
            Some(TabBarHit::Tab(index)) => {
                if let Some(target) = activation_target(index, self.tabs.len()) {
                    self.active = target;
                    self.clear_active_attention();
                    self.refresh_title();
                    self.dirty = true;
                }
            }
            None => {}
        }
        Ok(true)
    }

    /// Closes the tab at `index`, keeping the active index valid.
    ///
    /// Closing the only remaining tab requests application exit, matching the
    /// `CloseTab` action.
    pub(crate) fn close_tab_at(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        match active_after_close(self.tabs.len(), self.active, index) {
            Some(active) => {
                self.tabs.remove(index);
                self.active = active;
                self.refresh_title();
                self.dirty = true;
            }
            None => self.should_exit = true,
        }
    }
}

/// Computes the new active index after closing `closing` out of `count` tabs,
/// or `None` when the last remaining tab was closed and the window should exit.
#[must_use]
pub(super) fn active_after_close(count: usize, active: usize, closing: usize) -> Option<usize> {
    if count <= 1 || closing >= count {
        return None;
    }
    let remaining = count - 1;
    Some(if closing < active {
        active - 1
    } else {
        active.min(remaining - 1)
    })
}

/// Computes the tab to activate for a click, or `None` when out of range.
#[must_use]
pub(super) fn activation_target(clicked: usize, count: usize) -> Option<usize> {
    (clicked < count).then_some(clicked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_before_active_shifts_active_left() {
        assert_eq!(active_after_close(3, 2, 0), Some(1));
        assert_eq!(active_after_close(4, 3, 1), Some(2));
    }

    #[test]
    fn closing_active_or_after_keeps_valid_neighbor() {
        assert_eq!(active_after_close(3, 1, 1), Some(1));
        assert_eq!(active_after_close(3, 2, 2), Some(1));
        assert_eq!(active_after_close(3, 0, 2), Some(0));
        assert_eq!(active_after_close(2, 1, 0), Some(0));
    }

    #[test]
    fn closing_last_or_invalid_requests_exit() {
        assert_eq!(active_after_close(1, 0, 0), None);
        assert_eq!(active_after_close(3, 0, 3), None);
    }

    #[test]
    fn activation_accepts_valid_indices_and_ignores_out_of_range() {
        assert_eq!(activation_target(2, 3), Some(2));
        assert_eq!(activation_target(0, 3), Some(0));
        assert_eq!(activation_target(3, 3), None);
    }
}
