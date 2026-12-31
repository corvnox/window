// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings modal backdrop, panel frame and layout metrics.

use crate::ui::{Canvas, SettingsState};

use super::super::palette::Palette;

pub(super) struct SettingsPanel {
    pub(super) inner_x: u32,
    pub(super) inner_w: u32,
    pub(super) panel_y: u32,
    pub(super) panel_h: u32,
    pub(super) pad: u32,
    pub(super) header_h: u32,
    pub(super) row_h: u32,
    pub(super) footer_h: u32,
    pub(super) count: usize,
    pub(super) visible: usize,
}

pub(super) fn paint_settings_panel(
    canvas: &mut Canvas,
    colors: &Palette,
    width: u32,
    height: u32,
    settings: &SettingsState,
    scale: f32,
) -> SettingsPanel {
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
        .max(240);
    let pad = (14.0 * scale).round().max(8.0) as u32;
    let row_h = (32.0 * scale).round().max(24.0) as u32;
    let header_h = (44.0 * scale).round().max(30.0) as u32;
    let footer_h = (30.0 * scale).round().max(22.0) as u32;
    let count = settings.field_count();
    let max_rows = ((height.saturating_sub(margin * 2 + pad * 2 + header_h + footer_h))
        / row_h.max(1))
    .clamp(1, 12) as usize;
    let visible = count.min(max_rows);
    let panel_h = pad
        .saturating_add(header_h)
        .saturating_add(row_h.saturating_mul(visible as u32))
        .saturating_add(footer_h)
        .saturating_add(pad)
        .min(height.saturating_sub(margin * 2).max(160));
    let panel_x = (width.saturating_sub(panel_w)) / 2;
    let panel_y = (height.saturating_sub(panel_h)) / 2;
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
    SettingsPanel {
        inner_x: panel_x + pad,
        inner_w: panel_w.saturating_sub(pad * 2),
        panel_y,
        panel_h,
        pad,
        header_h,
        row_h,
        footer_h,
        count,
        visible,
    }
}
