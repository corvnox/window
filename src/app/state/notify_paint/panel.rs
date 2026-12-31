// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared dimmed backdrop and centered panel frame for host modals.

use crate::app::state::paint::Palette;
use crate::ui::{Canvas, Color};

pub(super) struct Panel {
    pub(super) inner_x: u32,
    pub(super) inner_w: u32,
    pub(super) panel_y: u32,
    pub(super) panel_h: u32,
    pub(super) pad: u32,
    pub(super) header_h: u32,
    pub(super) footer_h: u32,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_panel(
    canvas: &mut Canvas,
    colors: &Palette,
    width: u32,
    height: u32,
    scale: f32,
    max_width: f32,
    body_h: f32,
) -> Panel {
    canvas.fill_rect(
        0,
        0,
        width as i32,
        height as i32,
        Color::rgba(0, 0, 0, if colors.light { 70 } else { 110 }),
    );
    let margin = (28.0 * scale).round().max(12.0) as u32;
    let pad = (14.0 * scale).round().max(6.0) as u32;
    let header_h = (36.0 * scale).round().max(22.0) as u32;
    let footer_h = (28.0 * scale).round().max(18.0) as u32;
    let panel_w = ((max_width * scale).round() as u32)
        .min(width.saturating_sub(margin * 2))
        .max(180);
    let content_h = pad
        .saturating_add(header_h)
        .saturating_add((body_h * scale).round().max(20.0) as u32)
        .saturating_add(footer_h)
        .saturating_add(pad);
    let panel_h = content_h.min(height.saturating_sub(margin * 2).max(80));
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
    Panel {
        inner_x: panel_x + pad,
        inner_w: panel_w.saturating_sub(pad * 2),
        panel_y,
        panel_h,
        pad,
        header_h,
        footer_h,
    }
}
