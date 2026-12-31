// SPDX-License-Identifier: GPL-3.0-or-later

//! Sidebar module list rows with accent dots.

use crate::ui::{Canvas, UiFont};

use super::palette::Palette;
use super::text::{Align, center_y, draw_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_sidebar_modules(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    left: i32,
    content_w: u32,
    row_h: i32,
    bottom: i32,
    cursor_y: &mut i32,
    modules: &[&'static str],
    scale: f32,
) {
    let dot_r = (2.5 * scale).max(1.8);
    for module in modules {
        if *cursor_y + row_h > bottom {
            break;
        }
        let cy = *cursor_y as f32 + row_h as f32 / 2.0;
        canvas.circle(left as f32 + dot_r + 2.0, cy, dot_r, colors.accent);
        let text_x = left + (16.0 * scale).round() as i32;
        let text_y = center_y(*cursor_y, row_h as u32, font);
        draw_text(
            canvas,
            font,
            module,
            text_x,
            text_y,
            colors.fg.mix(colors.muted, 20),
            content_w.saturating_sub((16.0 * scale).round() as u32),
            Align::Left,
        );
        *cursor_y += row_h;
    }
}
