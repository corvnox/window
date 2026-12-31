// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette result rows and empty-state message.

use crate::ui::{Canvas, PaletteState, UiFont};

use super::super::palette::Palette;
use super::super::text::{Align, center_y, draw_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_palette_rows(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    inner_x: u32,
    inner_w: u32,
    rows_y: u32,
    row_h: u32,
    pad: u32,
    search_h: u32,
    panel_h: u32,
    scale: f32,
    palette: &PaletteState,
) {
    let qpad = (12.0 * scale).round().max(6.0) as i32;
    let filtered = palette.filtered();
    if filtered.is_empty() {
        let y = center_y(rows_y as i32, row_h, font);
        canvas.text(
            font,
            "No matching commands",
            inner_x as i32 + qpad,
            y,
            colors.muted,
            inner_w.saturating_sub(qpad as u32),
        );
        return;
    }
    let selected = palette.selected_index();
    let max_rows =
        ((panel_h.saturating_sub(pad * 2 + search_h + pad)) / row_h.max(1)).max(1) as usize;
    let visible = filtered.len().min(max_rows);
    let start = if filtered.len() <= visible {
        0
    } else {
        selected
            .saturating_sub(visible / 2)
            .min(filtered.len() - visible)
    };
    for slot in 0..visible {
        let index = start + slot;
        let Some(command) = filtered.get(index) else {
            break;
        };
        let row_y = rows_y + row_h * slot as u32;
        let is_selected = index == selected;
        if is_selected {
            canvas.rounded_rect(
                (inner_x as i32 - 2) as f32,
                (row_y as i32 + 2) as f32,
                (inner_w + 4) as f32,
                (row_h.saturating_sub(4)) as f32,
                (7.0 * scale).max(4.0),
                colors.select,
            );
        }
        let text_y = center_y(row_y as i32, row_h, font);
        let shortcut_w = small.measure(command.shortcut).min(inner_w / 3);
        let label_w = inner_w.saturating_sub(shortcut_w.saturating_add(qpad as u32 * 2));
        draw_text(
            canvas,
            font,
            command.label,
            inner_x as i32 + qpad,
            text_y,
            if is_selected {
                colors.fg
            } else {
                colors.fg.mix(colors.muted, 28)
            },
            label_w.max(1),
            Align::Left,
        );
        if shortcut_w > 0 {
            let sy = center_y(row_y as i32, row_h, small);
            draw_text(
                canvas,
                small,
                command.shortcut,
                inner_x as i32 + qpad,
                sy,
                colors.muted,
                inner_w.saturating_sub(qpad as u32 * 2),
                Align::Right,
            );
        }
    }
}
