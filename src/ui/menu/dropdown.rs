// SPDX-License-Identifier: GPL-3.0-or-later

//! System-font dropdown panel layout.

use corvnox_skins::MenuEntry;

use crate::panes::Rect;
use crate::ui::UiFont;

/// Laid-out dropdown item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropdownItemLayout {
    /// Entry metadata.
    pub entry: MenuEntry,
    /// Item rectangle in window pixels.
    pub rect: Rect,
}

/// Laid-out dropdown panel and its items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropdownLayout {
    /// Panel rectangle in window pixels.
    pub panel: Rect,
    /// Item rectangles in entry order.
    pub items: Vec<DropdownItemLayout>,
}

/// Lays out a dropdown panel below `anchor`, clamped into the window.
#[must_use]
pub fn dropdown_layout(
    font: &mut UiFont,
    small: &mut UiFont,
    anchor: Rect,
    entries: &[MenuEntry],
    window_width: u32,
    window_height: u32,
    scale: f32,
) -> DropdownLayout {
    let pad = (10.0 * scale).round().max(6.0) as u32;
    let row_h = (30.0 * scale).round().max(22.0) as u32;
    let gap = (10.0 * scale).round().max(6.0) as u32;
    let mut max_label = 0_u32;
    let mut max_shortcut = 0_u32;
    for entry in entries {
        max_label = max_label.max(font.measure(entry.label));
        max_shortcut = max_shortcut.max(small.measure(entry.shortcut));
    }
    let content_w = max_label
        .saturating_add(if max_shortcut > 0 {
            max_shortcut + gap
        } else {
            0
        })
        .max(160);
    let panel_w = content_w.saturating_add(pad * 2).max(180);
    let panel_w = panel_w.min(window_width.max(1));
    let panel_h = row_h
        .saturating_mul(u32::try_from(entries.len()).unwrap_or(u32::MAX))
        .saturating_add(pad * 2)
        .min(window_height.max(1));
    let x = anchor.x.min(window_width.saturating_sub(panel_w));
    let below = anchor.y.saturating_add(anchor.height).saturating_add(4);
    let y = if below.saturating_add(panel_h) <= window_height {
        below
    } else {
        window_height.saturating_sub(panel_h)
    };
    let panel = Rect::new(x, y, panel_w, panel_h);
    let mut items = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let item_y = panel
            .y
            .saturating_add(pad)
            .saturating_add(row_h.saturating_mul(index as u32));
        if item_y.saturating_add(row_h) > panel.y.saturating_add(panel_h) {
            break;
        }
        items.push(DropdownItemLayout {
            entry: *entry,
            rect: Rect::new(
                panel.x.saturating_add(pad / 2),
                item_y,
                panel.width.saturating_sub(pad),
                row_h,
            ),
        });
    }
    DropdownLayout { panel, items }
}
