// SPDX-License-Identifier: GPL-3.0-or-later

//! Mouse press and release handling on the custom titlebar.

use std::time::Instant;

use winit::event::{ElementState, MouseButton};

use crate::app::state::AppState;
use crate::ui::{TitlebarButton, TitlebarHit};

use super::titlebar::is_double_click;

impl AppState {
    /// Handles a mouse button press/release on the custom titlebar.
    ///
    /// Returns `true` when the titlebar consumed the event. Left-click on the
    /// drag area starts `drag_window` (or toggles maximize on double-click);
    /// the three buttons minimize, toggle maximize and close the window.
    pub(crate) fn handle_titlebar_mouse(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) -> bool {
        let Some(geometry) = self.titlebar_geometry() else {
            return false;
        };
        let position = self.cursor;
        let hit = geometry.hit(position.x, position.y);
        if hit == TitlebarHit::Outside {
            return false;
        }
        if button != MouseButton::Left {
            return true;
        }
        if state == ElementState::Pressed {
            match hit {
                TitlebarHit::Button(TitlebarButton::Minimize) => self.window.set_minimized(true),
                TitlebarHit::Button(TitlebarButton::Maximize) => {
                    let maximized = self.window.is_maximized();
                    self.window.set_maximized(!maximized);
                }
                TitlebarHit::Button(TitlebarButton::Close) => self.should_exit = true,
                TitlebarHit::Drag => {
                    let now = Instant::now();
                    if is_double_click(self.last_titlebar_click, now, position) {
                        self.last_titlebar_click = None;
                        let maximized = self.window.is_maximized();
                        self.window.set_maximized(!maximized);
                    } else {
                        self.last_titlebar_click = Some((now, position));
                        // Best effort: compositors may refuse interactive moves
                        // (e.g. tiling Wayland compositors); never fatal.
                        let _ = self.window.drag_window();
                    }
                }
                TitlebarHit::Outside => {}
            }
        }
        true
    }
}
