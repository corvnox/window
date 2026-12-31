// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu layout state and hit-testing.

use crate::panes::Rect;

use super::action::ContextMenuAction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Item {
    pub(super) action: ContextMenuAction,
    pub(super) rect: Rect,
}

/// Laid-out terminal context menu in window pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMenu {
    pub(super) panel: Rect,
    pub(super) items: Vec<Item>,
    pub(super) labels: Vec<&'static str>,
    pub(super) row_height: u32,
    pub(super) pad_x: u32,
    pub(super) copy_enabled: bool,
}

impl ContextMenu {
    /// Panel rectangle in window pixels.
    #[must_use]
    pub const fn panel(&self) -> Rect {
        self.panel
    }

    /// Whether `(x, y)` lies inside the menu panel.
    #[must_use]
    pub fn contains(&self, x: f64, y: f64) -> bool {
        self.panel.contains_point(x, y)
    }

    /// Action under `(x, y)`, ignoring disabled items.
    #[must_use]
    pub fn action_at(&self, x: f64, y: f64) -> Option<ContextMenuAction> {
        if !self.contains(x, y) {
            return None;
        }
        let item = self
            .items
            .iter()
            .find(|item| item.rect.contains_point(x, y))?;
        if item.action == ContextMenuAction::Copy && !self.copy_enabled {
            None
        } else {
            Some(item.action)
        }
    }

    pub(super) fn enabled(&self, action: ContextMenuAction) -> bool {
        action != ContextMenuAction::Copy || self.copy_enabled
    }
}
