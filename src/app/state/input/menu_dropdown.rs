// SPDX-License-Identifier: GPL-3.0-or-later

//! Open dropdown menu item selection and dismissal.

use winit::event::{ElementState, MouseButton};

use crate::ui::MenuGroup;

use crate::app::state::AppState;
use crate::error::WindowError;
use crate::panes::Rect;
use crate::ui::{HeadingLayout, dropdown_layout, entries_for_group};

use super::menu::action_for_menu;

impl AppState {
    /// Handles clicks inside an open dropdown; `None` lets the caller continue
    /// with bar or outside-click dismissal.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn handle_open_dropdown_menu(
        &mut self,
        open_index: usize,
        groups: &[&MenuGroup],
        headings: &[HeadingLayout],
        bar: Rect,
        button: MouseButton,
        state: ElementState,
        scale: f32,
        width: u32,
        height: u32,
    ) -> Result<Option<bool>, WindowError> {
        let cursor = self.cursor;
        let Some(group) = groups.get(open_index) else {
            self.menu_open = None;
            self.dirty = true;
            return Ok(None);
        };
        let skin = self.chrome.skin.clone();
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
            width,
            height,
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
            return Ok(Some(true));
        }
        Ok(None)
    }
}
