// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip click routing for new-tab, close and activation hits.

use winit::event::{ElementState, MouseButton};

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::input::Action;
use crate::ui::TabBarHit;

use super::close::activation_target;

impl AppState {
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
}
