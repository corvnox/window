// SPDX-License-Identifier: GPL-3.0-or-later

//! Paste confirmation modal backdrop, panel frame and layout metrics.

use crate::app::state::paint::Palette;
use crate::ui::{Canvas, Color};

pub(super) struct PastePanel {
    pub(super) inner_x: u32,
    pub(super) inner_w: u32,
    pub(super) qpad: i32,
    pub(super) panel_y: u32,
    pub(super) pad: u32,
    pub(super) header_h: u32,
    pub(super) preview_h: u32,
    pub(super) footer_h: u32,
}

pub(super) fn paint_paste_panel(
    canvas: &mut Canvas,
    colors: &Palette,
    width: u32,
    height: u32,
    scale: f32,
) -> PastePanel {
    canvas.fill_rect(
        0,
        0,
        width as i32,
        height as i32,
        Color::rgba(0, 0, 0, if colors.light { 80 } else { 120 }),
    );
    let margin = (28.0 * scale).round().max(16.0) as u32;
    let pad = (14.0 * scale).round().max(8.0) as u32;
    let header_h = (40.0 * scale).round().max(28.0) as u32;
    let preview_h = (44.0 * scale).round().max(32.0) as u32;
    let footer_h = (28.0 * scale).round().max(20.0) as u32;
    let panel_w = ((560.0 * scale).round() as u32)
        .min(width.saturating_sub(margin * 2))
        .max(220);
    let content_h = pad
        .saturating_add(header_h)
        .saturating_add(preview_h)
        .saturating_add(pad)
        .saturating_add(footer_h)
        .saturating_add(pad);
    let panel_h = content_h.min(height.saturating_sub(margin * 2).max(120));
    let panel_x = width.saturating_sub(panel_w) / 2;
    let panel_y = height.saturating_sub(panel_h) / 2;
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
    let qpad = (12.0 * scale).round().max(6.0) as i32;
    PastePanel {
        inner_x,
        inner_w,
        qpad,
        panel_y,
        pad,
        header_h,
        preview_h,
        footer_h,
    }
}
