// SPDX-License-Identifier: GPL-3.0-or-later

//! Input routing for overlays and the client-side titlebar.

use std::time::{Duration, Instant};

use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};

use corvnox_skins::MenuCommand;

use crate::error::WindowError;
use crate::input::{Action, UiKey};
use crate::ui::{
    OverlayOutcome, TitlebarButton, TitlebarGeometry, TitlebarHit, dropdown_layout,
    entries_for_group, heading_layout, menu_groups,
};

use super::AppState;

const DOUBLE_CLICK_WINDOW: Duration = Duration::from_millis(400);
const DOUBLE_CLICK_DISTANCE: f64 = 6.0;

impl AppState {
    /// Whether the palette, settings or paste-confirmation modal is open.
    #[must_use]
    pub fn overlay_open(&self) -> bool {
        self.overlays.is_open() || self.history_search.is_some()
    }

    /// Routes a logical key to the open overlay.
    ///
    /// Returns `false` when no overlay is open so the caller continues with
    /// shortcuts and terminal input.
    pub(crate) fn handle_overlay_key(&mut self, key: UiKey) -> Result<bool, WindowError> {
        match self.overlays.handle_key(key) {
            OverlayOutcome::Ignored => Ok(false),
            OverlayOutcome::Handled => {
                self.dirty = true;
                Ok(true)
            }
            OverlayOutcome::ApplyAction(action) => {
                self.apply_action(action)?;
                self.dirty = true;
                Ok(true)
            }
            OverlayOutcome::ApplyConfig(config) => {
                self.apply_config(config.clone())?;
                self.persist_config(&config);
                self.dirty = true;
                Ok(true)
            }
            OverlayOutcome::ConfirmPaste(text) => {
                self.send_paste_text(&text)?;
                self.dirty = true;
                Ok(true)
            }
        }
    }

    /// Titlebar hit geometry for the current window size, when drawn.
    fn titlebar_geometry(&self) -> Option<TitlebarGeometry> {
        let width = self.window.inner_size().width;
        TitlebarGeometry::from_definition(
            width,
            self.chrome.titlebar_height,
            self.chrome.menu_bar_height,
            &self.chrome.skin,
            self.scale,
        )
    }

    /// Whether `position` lies in the attached menu bar module.
    #[must_use]
    pub(crate) fn menu_bar_contains(&self, position: PhysicalPosition<f64>) -> bool {
        if self.chrome.menu_bar_height == 0 {
            return false;
        }
        let size = self.window.inner_size();
        self.chrome
            .menu_bar_rect(size.width, size.height)
            .contains_point(position.x, position.y)
    }

    /// Whether a dropdown menu is currently open.
    #[must_use]
    pub(crate) const fn menu_is_open(&self) -> bool {
        self.menu_open.is_some()
    }

    /// Closes any open dropdown menu, marking the frame dirty when needed.
    pub(crate) fn close_menu(&mut self) {
        if self.menu_open.take().is_some() {
            self.dirty = true;
        }
    }

    /// Handles a mouse button event on the actionable menu bar and open
    /// dropdown menu.
    ///
    /// Returns `true` when the menu bar/dropdown consumed the event. Left
    /// clicks on headings open or close a dropdown; left clicks on items apply
    /// the mapped host action; clicks elsewhere dismiss an open dropdown.
    pub(crate) fn handle_menu_mouse(
        &mut self,
        button: MouseButton,
        state: ElementState,
    ) -> Result<bool, WindowError> {
        if self.overlays.is_open() {
            return Ok(false);
        }
        if self.chrome.menu_bar_height == 0 {
            self.close_menu();
            return Ok(false);
        }
        let size = self.window.inner_size();
        let bar = self.chrome.menu_bar_rect(size.width, size.height);
        if bar.width == 0 || bar.height == 0 {
            self.close_menu();
            return Ok(false);
        }
        let scale = self.scale as f32;
        let skin = self.chrome.skin.clone();
        let groups = menu_groups(&skin);
        let headings = heading_layout(&mut self.ui_small, bar, &groups, scale);
        let cursor = self.cursor;
        if let Some(open_index) = self.menu_open {
            if let Some(group) = groups.get(open_index) {
                let entries = entries_for_group(&self.skins, &skin, group);
                let anchor = headings
                    .iter()
                    .find(|heading| heading.index == open_index)
                    .map_or(bar, |heading| heading.rect);
                let layout = dropdown_layout(
                    &mut self.ui_font,
                    &mut self.ui_small,
                    anchor,
                    &entries,
                    size.width,
                    size.height,
                    scale,
                );
                if layout.panel.contains_point(cursor.x, cursor.y) {
                    if button == MouseButton::Left
                        && state == ElementState::Pressed
                        && let Some(item) = layout
                            .items
                            .iter()
                            .find(|item| item.rect.contains_point(cursor.x, cursor.y))
                    {
                        let command = item.entry.command;
                        self.menu_open = None;
                        self.dirty = true;
                        let action = action_for_menu(command);
                        self.apply_action(action)?;
                    }
                    return Ok(true);
                }
            } else {
                self.menu_open = None;
                self.dirty = true;
            }
        }
        if bar.contains_point(cursor.x, cursor.y) {
            if button == MouseButton::Left && state == ElementState::Pressed {
                if let Some(heading) = headings
                    .iter()
                    .find(|heading| heading.rect.contains_point(cursor.x, cursor.y))
                {
                    self.menu_open = if self.menu_open == Some(heading.index) {
                        None
                    } else {
                        Some(heading.index)
                    };
                } else {
                    self.menu_open = None;
                }
                self.dirty = true;
            }
            return Ok(true);
        }
        if self.menu_open.is_some() {
            if button == MouseButton::Left && state == ElementState::Pressed {
                self.menu_open = None;
                self.dirty = true;
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// Whether the cursor point lies on the custom titlebar strip.
    #[must_use]
    pub(crate) fn titlebar_contains(&self, position: PhysicalPosition<f64>) -> bool {
        self.titlebar_geometry()
            .is_some_and(|geometry| geometry.contains(position.x, position.y))
    }

    /// Updates which titlebar button is hovered; marks the frame dirty on change.
    pub(crate) fn update_titlebar_hover(&mut self, position: PhysicalPosition<f64>) {
        let hovered = if self.overlays.is_open() {
            None
        } else {
            self.titlebar_geometry().and_then(|geometry| {
                match geometry.hit(position.x, position.y) {
                    TitlebarHit::Button(button) => Some(button),
                    TitlebarHit::Drag | TitlebarHit::Outside => None,
                }
            })
        };
        if hovered != self.titlebar_hover {
            self.titlebar_hover = hovered;
            self.dirty = true;
        }
    }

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

/// Maps a skin menu command onto the host action it triggers.
#[must_use]
pub(crate) const fn action_for_menu(command: MenuCommand) -> Action {
    match command {
        MenuCommand::NewTab => Action::NewTab,
        MenuCommand::CloseTab => Action::CloseTab,
        MenuCommand::NextTab => Action::NextTab,
        MenuCommand::PreviousTab => Action::PreviousTab,
        MenuCommand::SplitVertical => Action::SplitVertical,
        MenuCommand::SplitHorizontal => Action::SplitHorizontal,
        MenuCommand::ClosePane => Action::ClosePane,
        MenuCommand::Copy => Action::CopyScreen,
        MenuCommand::Paste => Action::PasteClipboard,
        MenuCommand::TogglePalette => Action::TogglePalette,
        MenuCommand::OpenSettings => Action::OpenSettings,
        MenuCommand::NextSkin => Action::NextSkin,
        MenuCommand::PreviousSkin => Action::PreviousSkin,
        MenuCommand::ToggleTabBar => Action::ToggleTabBar,
        MenuCommand::ToggleMenuBar => Action::ToggleMenuBar,
        MenuCommand::ToggleStatusBar => Action::ToggleStatusBar,
        MenuCommand::ToggleSidebar => Action::ToggleSidebar,
        MenuCommand::ToggleFullscreen => Action::ToggleFullscreen,
        MenuCommand::Quit => Action::Quit,
    }
}

fn is_double_click(
    previous: Option<(Instant, PhysicalPosition<f64>)>,
    now: Instant,
    position: PhysicalPosition<f64>,
) -> bool {
    let Some((when, then)) = previous else {
        return false;
    };
    if !position.x.is_finite() || !position.y.is_finite() {
        return false;
    }
    now.checked_duration_since(when)
        .is_some_and(|elapsed| elapsed <= DOUBLE_CLICK_WINDOW)
        && (position.x - then.x).abs() <= DOUBLE_CLICK_DISTANCE
        && (position.y - then.y).abs() <= DOUBLE_CLICK_DISTANCE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn position(x: f64, y: f64) -> PhysicalPosition<f64> {
        PhysicalPosition::new(x, y)
    }

    #[test]
    fn double_click_requires_short_interval_and_nearby_pointer() {
        let base = Instant::now();
        let previous = Some((base, position(100.0, 10.0)));
        assert!(is_double_click(
            previous,
            base + Duration::from_millis(120),
            position(103.0, 12.0)
        ));
        assert!(is_double_click(
            previous,
            base + Duration::from_millis(400),
            position(100.0, 10.0)
        ));
        assert!(!is_double_click(
            previous,
            base + Duration::from_millis(450),
            position(100.0, 10.0)
        ));
        assert!(!is_double_click(
            previous,
            base + Duration::from_millis(100),
            position(110.0, 10.0)
        ));
        assert!(!is_double_click(None, base, position(100.0, 10.0)));
        assert!(!is_double_click(
            previous,
            base + Duration::from_millis(100),
            position(f64::NAN, 10.0)
        ));
        // A clock that appears earlier than the previous click is rejected.
        assert!(!is_double_click(
            Some((base + Duration::from_secs(1), position(100.0, 10.0))),
            base,
            position(100.0, 10.0)
        ));
    }
}
