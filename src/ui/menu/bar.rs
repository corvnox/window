// SPDX-License-Identifier: GPL-3.0-or-later

//! Bitmap-font menu bar button layout.

use corvnox_skins::MenuEntry;

use crate::panes::Rect;
use crate::ui::{text_height, text_width};

/// One laid-out menu bar button in window pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuItemRect {
    /// Index into the skin menu entry slice.
    pub index: usize,
    /// Button rectangle.
    pub rect: Rect,
}

/// Lays out menu bar buttons left to right at `scale`, clipping to `width`.
#[must_use]
pub fn layout_menu(
    entries: &[MenuEntry],
    width: u32,
    height: u32,
    scale: u32,
) -> Vec<MenuItemRect> {
    if entries.is_empty() || width == 0 || height == 0 {
        return Vec::new();
    }
    let scale = scale.clamp(1, 8);
    let pad = (6 * scale).max(1);
    let gap = (2 * scale).max(1);
    let text_h = text_height(scale);
    let y = height.saturating_sub(text_h) / 2;
    let mut items = Vec::new();
    let mut x = 0_u32;
    for (index, entry) in entries.iter().enumerate() {
        if x >= width {
            break;
        }
        let label_w = text_width(entry.label, scale);
        let slot = label_w.saturating_add(pad.saturating_mul(2)).max(1);
        let available = width.saturating_sub(x);
        let w = slot.min(available).max(1);
        items.push(MenuItemRect {
            index,
            rect: Rect::new(x, y, w, height),
        });
        x = x.saturating_add(slot).saturating_add(gap);
    }
    items
}
