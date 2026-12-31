// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette query field painting.

use crate::ui::{Canvas, PaletteState, UiFont};

use super::super::palette::Palette;
use super::super::text::{Align, center_y, draw_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_palette_search(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    palette: &PaletteState,
    inner_x: u32,
    inner_w: u32,
    search_y: u32,
    search_h: u32,
    scale: f32,
) {
    canvas.rounded_rect(
        inner_x as f32,
        search_y as f32,
        inner_w as f32,
        search_h as f32,
        (8.0 * scale).max(5.0),
        colors.recessed,
    );
    let query_color = if palette.query.is_empty() {
        colors.muted
    } else {
        colors.fg
    };
    let query_text = if palette.query.is_empty() {
        "Type a command…"
    } else {
        palette.query.as_str()
    };
    let qpad = (12.0 * scale).round().max(6.0) as i32;
    let qy = center_y(search_y as i32, search_h, font);
    draw_text(
        canvas,
        font,
        query_text,
        inner_x as i32 + qpad,
        qy,
        query_color,
        inner_w.saturating_sub(qpad as u32 * 2),
        Align::Left,
    );
}
