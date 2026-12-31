// SPDX-License-Identifier: GPL-3.0-or-later

//! Unified confirmation modal painting (links, dropped files, SSH, install).

use crate::app::state::notify_paint::panel::paint_panel;
use crate::app::state::paint::{Align, Palette, center_y, draw_text};
use crate::ui::{Canvas, UiFont};

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_confirm_overlay(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    width: u32,
    height: u32,
    summary: &str,
    scale: f32,
) {
    let panel = paint_panel(canvas, colors, width, height, scale, 540.0, 54.0);
    let top = panel.panel_y + panel.pad;
    draw_text(
        canvas,
        font,
        "Confirm action",
        panel.inner_x as i32,
        center_y(top as i32, panel.header_h, font),
        colors.accent,
        panel.inner_w,
        Align::Left,
    );
    let body_top = top + panel.header_h;
    let body_h = panel
        .panel_h
        .saturating_sub(panel.pad * 2 + panel.header_h + panel.footer_h);
    let inner = panel.inner_w.saturating_sub(16);
    canvas.rounded_rect(
        panel.inner_x as f32,
        body_top as f32,
        panel.inner_w as f32,
        body_h as f32,
        (8.0 * scale).max(5.0),
        colors.recessed,
    );
    draw_text(
        canvas,
        small,
        summary,
        panel.inner_x as i32 + 8,
        center_y(body_top as i32, body_h, small),
        colors.fg,
        inner,
        Align::Left,
    );
    let footer_y = panel.panel_y + panel.panel_h - panel.pad - panel.footer_h;
    draw_text(
        canvas,
        small,
        "Enter / Y confirm    Esc / N cancel",
        panel.inner_x as i32,
        center_y(footer_y as i32, panel.footer_h, small),
        colors.muted,
        panel.inner_w,
        Align::Center,
    );
}
