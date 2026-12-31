// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings field rows, value labels and footer hint.

use crate::ui::{Canvas, SettingsState, UiFont};

use super::super::palette::Palette;
use super::super::text::{Align, center_y, draw_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_settings_rows(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    settings: &SettingsState,
    inner_x: u32,
    inner_w: u32,
    rows_y: u32,
    row_h: u32,
    pad: u32,
    footer_h: u32,
    panel_y: u32,
    panel_h: u32,
    count: usize,
    visible: usize,
    scale: f32,
) {
    let qpad = (12.0 * scale).round().max(6.0) as i32;
    let selected = settings.selected();
    let start = if count <= visible {
        0
    } else {
        selected.saturating_sub(visible / 2).min(count - visible)
    };
    for slot in 0..visible {
        let index = start + slot;
        let field = settings.field_at(index);
        let value = settings.value_of(field);
        let row_y = rows_y + row_h * slot as u32;
        let is_selected = index == selected;
        if is_selected {
            canvas.rounded_rect(
                (inner_x as i32 - 4) as f32,
                (row_y as i32 + 2) as f32,
                (inner_w + 8) as f32,
                (row_h.saturating_sub(4)) as f32,
                (7.0 * scale).max(4.0),
                colors.select,
            );
        }
        let text_y = center_y(row_y as i32, row_h, font);
        let value_w = small.measure(&value).min(inner_w / 2);
        let label_w = inner_w.saturating_sub(value_w.saturating_add(qpad as u32 * 3));
        draw_text(
            canvas,
            font,
            field.label(),
            inner_x as i32 + qpad,
            text_y,
            if is_selected {
                colors.fg
            } else {
                colors.fg.mix(colors.muted, 25)
            },
            label_w.max(1),
            Align::Left,
        );
        let vy = center_y(row_y as i32, row_h, small);
        draw_text(
            canvas,
            small,
            &value,
            inner_x as i32 + qpad,
            vy,
            if is_selected { colors.fg } else { colors.muted },
            inner_w.saturating_sub(qpad as u32 * 2),
            Align::Right,
        );
    }
    let hint = "Up/Down select   Left/Right adjust   Space toggle   Enter apply   Esc cancel";
    let hint_y = panel_y + panel_h - pad - footer_h + (10.0 * scale) as u32;
    draw_text(
        canvas,
        small,
        hint,
        inner_x as i32,
        center_y(hint_y as i32, footer_h.saturating_sub(10), small),
        colors.muted,
        inner_w,
        Align::Center,
    );
}
