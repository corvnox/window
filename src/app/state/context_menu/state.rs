// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu open/close, hover tracking and model construction.

use winit::dpi::PhysicalPosition;

use crate::app::state::AppState;
use crate::ui::{ContextMenu, ContextMenuAction};

/// Open context-menu anchor and hovered item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ContextMenuState {
    pub(crate) anchor: PhysicalPosition<f64>,
    pub(crate) hovered: Option<ContextMenuAction>,
}

impl AppState {
    /// Whether the terminal context menu is currently open.
    #[must_use]
    pub(crate) const fn context_menu_open(&self) -> bool {
        self.context_menu.is_some()
    }

    /// Closes the context menu, marking the chrome dirty when it was open.
    pub(crate) fn close_context_menu(&mut self) -> bool {
        if self.context_menu.take().is_some() {
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub(crate) fn cancel_context_menu(&mut self) {
        let _ = self.close_context_menu();
    }

    /// Updates hover state while the menu is open; consumes motion while open.
    pub(crate) fn update_context_menu_hover(&mut self, position: PhysicalPosition<f64>) -> bool {
        let Some(state) = self.context_menu else {
            return false;
        };
        let Some(menu) = self.context_menu_model() else {
            self.close_context_menu();
            return true;
        };
        let hovered = menu.action_at(position.x, position.y);
        if hovered != state.hovered {
            self.context_menu = Some(ContextMenuState { hovered, ..state });
            self.dirty = true;
        }
        true
    }

    pub(crate) fn context_menu_model(&mut self) -> Option<ContextMenu> {
        let state = self.context_menu?;
        let size = self.window.inner_size();
        let copy_enabled = {
            let tab = self.active_tab();
            let active = tab.layout.active();
            tab.selection_for(active).normalized().is_some()
        };
        let link_extra: &[(ContextMenuAction, &'static str)] =
            if self.config.links.enabled && self.workspace.link_hover.uri().is_some() {
                &[
                    (ContextMenuAction::OpenLink, "Open link"),
                    (ContextMenuAction::CopyLink, "Copy link"),
                ]
            } else {
                &[]
            };
        ContextMenu::new_with_items(
            state.anchor.x,
            state.anchor.y,
            size.width,
            size.height,
            &mut self.ui_small,
            copy_enabled,
            self.scale,
            link_extra,
        )
    }
}
