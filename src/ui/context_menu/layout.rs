// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu layout construction.

use crate::panes::Rect;
use crate::ui::UiFont;

use super::action::{ContextMenuAction, ITEMS};
use super::model::{ContextMenu, Item};
use super::scale::scaled;

impl ContextMenu {
    /// Builds a context menu anchored at `(x, y)` and clamped to the window.
    #[must_use]
    pub fn new(
        x: f64,
        y: f64,
        width: u32,
        height: u32,
        font: &mut UiFont,
        copy_enabled: bool,
        scale: f64,
    ) -> Option<Self> {
        Self::new_with_items(x, y, width, height, font, copy_enabled, scale, &[])
    }

    /// Builds a menu with optional extra items appended (for links/tabs/panes).
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new_with_items(
        x: f64,
        y: f64,
        width: u32,
        height: u32,
        font: &mut UiFont,
        copy_enabled: bool,
        scale: f64,
        extra: &[(ContextMenuAction, &'static str)],
    ) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() || width == 0 || height == 0 {
            return None;
        }
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let inset = scaled(4.0, scale, 2, 12);
        let pad_x = scaled(12.0, scale, 6, 36);
        let row_height = font.height().saturating_add(scaled(10.0, scale, 6, 28));
        let mut entries: Vec<(ContextMenuAction, &'static str)> = ITEMS.to_vec();
        entries.extend_from_slice(extra);
        let max_label = entries
            .iter()
            .map(|(_, label)| font.measure(label))
            .max()
            .unwrap_or(0);
        let menu_width = max_label
            .saturating_add(pad_x.saturating_mul(2))
            .max(scaled(148.0, scale, 90, 420))
            .min(width);
        let menu_height = row_height
            .saturating_mul(entries.len() as u32)
            .saturating_add(inset.saturating_mul(2))
            .min(height);
        let max_x = width.saturating_sub(menu_width);
        let max_y = height.saturating_sub(menu_height);
        let panel_x = x.clamp(0.0, f64::from(max_x)) as u32;
        let panel_y = y.clamp(0.0, f64::from(max_y)) as u32;
        let item_width = menu_width.saturating_sub(inset.saturating_mul(2));
        let items: Vec<Item> = entries
            .iter()
            .enumerate()
            .map(|(index, (action, _))| Item {
                action: *action,
                rect: Rect::new(
                    panel_x.saturating_add(inset),
                    panel_y
                        .saturating_add(inset)
                        .saturating_add(row_height.saturating_mul(index as u32)),
                    item_width,
                    row_height,
                ),
            })
            .collect();
        let labels = entries.iter().map(|(_, label)| *label).collect();
        let panel = Rect::new(panel_x, panel_y, menu_width, menu_height);
        Some(Self {
            panel,
            items,
            labels,
            row_height,
            pad_x,
            copy_enabled,
        })
    }
}
