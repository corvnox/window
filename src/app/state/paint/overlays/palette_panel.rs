// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette backdrop, panel frame and layout metrics.

use crate::ui::{Canvas, PaletteState};

use super::super::palette::Palette;

pub(super) struct PalettePanel {
    pub(super) inner_x: u32,
    pub(super) inner_w: u32,
    pub(super) search_y: u32,
    pub(super) rows_y: u32,
    pub(super) row_h: u32,
    pub(super) pad: u32,
    pub(super) search_h: u32,
    pub(super) panel_h: u32,
}

pub(super) fn paint_palette_panel(
    canvas: &mut Canvas,
    colors: &Palette,
    width: u32,
    height: u32,
    palette: &PaletteState,
    scale: f32,
) -> PalettePanel {
    canvas.fill_rect(
        0,
        0,
        width as i32,
        height as i32,
        crate::ui::Color::rgba(0, 0, 0, if colors.light { 80 } else { 120 }),
    );
    let margin = (28.0 * scale).round().max(16.0) as u32;
    let panel_w = ((620.0 * scale).round() as u32)
        .min(width.saturating_sub(margin * 2))
        .max(220);
    let pad = (12.0 * scale).round().max(8.0) as u32;
    let row_h = (32.0 * scale).round().max(24.0) as u32;
    let search_h = (38.0 * scale).round().max(30.0) as u32;
    let filtered = palette.filtered();
    let visible_rows = filtered.len().clamp(1, 10);
    let panel_h = pad
        .saturating_add(search_h)
        .saturating_add(pad)
        .saturating_add(row_h.saturating_mul(visible_rows as u32))
        .saturating_add(pad)
        .min(height.saturating_sub(margin * 2).max(120));
    let panel_x = (width.saturating_sub(panel_w)) / 2;
    let panel_y = (margin as f32 + (height as f32 * 0.14))
        .min((height.saturating_sub(panel_h + margin)) as f32)
        .max(margin as f32) as u32;
    let radius = (14.0 * scale).max(8.0);
    canvas.shadow(
        panel_x as f32,
        panel_y as f32 + 8.0 * scale,
        panel_w as f32,
        panel_h as f32,
        radius,
        26.0 * scale,
        colors.shadow.with_alpha(190),
    );
    canvas.rounded_rect(
        panel_x as f32,
        panel_y as f32,
        panel_w as f32,
        panel_h as f32,
        radius,
        colors.panel,
    );
    canvas.rounded_rect_stroke(
        panel_x as f32,
        panel_y as f32,
        panel_w as f32,
        panel_h as f32,
        radius,
        1.0,
        colors.hairline,
    );
    let inner_x = panel_x + pad;
    let inner_w = panel_w.saturating_sub(pad * 2);
    let search_y = panel_y + pad;
    let rows_y = search_y + search_h + pad;
    PalettePanel {
        inner_x,
        inner_w,
        search_y,
        rows_y,
        row_h,
        pad,
        search_h,
        panel_h,
    }
}
