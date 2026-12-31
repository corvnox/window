// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar tab rows with active highlight and pane count suffix.

use crate::ui::{Canvas, UiFont};

use super::palette::Palette;
use super::text::{Align, center_y, draw_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_sidebar_tabs(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    left: i32,
    inner_w: i32,
    content_w: u32,
    row_h: i32,
    bottom: i32,
    cursor_y: &mut i32,
    tab_titles: &[String],
    tab_pane_counts: &[usize],
    active: usize,
    scale: f32,
) {
    for (index, title) in tab_titles.iter().enumerate() {
        if *cursor_y + row_h > bottom {
            break;
        }
        let is_active = index == active;
        let row_rect_x = (left - (4.0 * scale) as i32) as f32;
        let row_rect_y = (*cursor_y + (2.0 * scale) as i32) as f32;
        let row_w = (inner_w + (8.0 * scale) as i32).max(1) as f32;
        let row_h_f = (row_h as f32) - 4.0 * scale;
        if is_active {
            canvas.rounded_rect(
                row_rect_x,
                row_rect_y,
                row_w,
                row_h_f,
                (6.0 * scale).max(3.0),
                colors.select,
            );
            canvas.rounded_rect(
                row_rect_x + 1.0,
                row_rect_y + 3.0 * scale,
                (2.5 * scale).max(2.0),
                (row_h_f - 6.0 * scale).max(2.0),
                1.5 * scale,
                colors.accent,
            );
        }
        let text_x = left + (6.0 * scale).round() as i32;
        let text_w = (content_w.saturating_sub((8.0 * scale).round() as u32)).max(1);
        let text_y = center_y(*cursor_y, row_h as u32, font);
        let panes = tab_pane_counts.get(index).copied().unwrap_or(1);
        let suffix = if panes > 1 {
            format!("  ·{panes}")
        } else {
            String::new()
        };
        let label = format!("{title}{suffix}");
        draw_text(
            canvas,
            font,
            &label,
            text_x,
            text_y,
            if is_active { colors.fg } else { colors.muted },
            text_w,
            Align::Left,
        );
        *cursor_y += row_h;
    }
}
