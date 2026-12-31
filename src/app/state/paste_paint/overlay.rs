// SPDX-License-Identifier: GPL-3.0-or-later

//! Pasted-text confirmation modal title and risk header painting.

use crate::app::state::paint::{Align, Palette, center_y, draw_text};
use crate::ui::{Canvas, PasteConfirmState, UiFont};

use super::panel::paint_paste_panel;
use super::preview::paint_preview_and_hint;

/// Paints the unsafe-paste confirmation modal over the current frame.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_paste_overlay(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    small: &mut UiFont,
    width: u32,
    height: u32,
    paste: &PasteConfirmState,
    scale: f32,
) {
    let panel = paint_paste_panel(canvas, colors, width, height, scale);
    let title_y = center_y(
        panel.panel_y as i32 + panel.pad as i32,
        panel.header_h,
        font,
    );
    draw_text(
        canvas,
        font,
        "Paste protection",
        panel.inner_x as i32,
        title_y,
        colors.accent,
        panel.inner_w,
        Align::Left,
    );
    let risk_line = paste
        .risk()
        .map(|risk| {
            let reasons = risk.reasons();
            if reasons.is_empty() {
                format!("{} bytes", risk.bytes)
            } else {
                format!("{} • {} bytes", reasons.join(", "), risk.bytes)
            }
        })
        .unwrap_or_else(|| "unsafe clipboard text".to_owned());
    let risk_y = center_y(
        panel.panel_y as i32 + panel.pad as i32 + panel.header_h as i32,
        panel.preview_h.saturating_sub(panel.preview_h / 2),
        small,
    );
    draw_text(
        canvas,
        small,
        &risk_line,
        panel.inner_x as i32 + panel.qpad,
        risk_y,
        colors.muted,
        panel.inner_w.saturating_sub(panel.qpad as u32 * 2),
        Align::Left,
    );
    let preview_top = panel.panel_y + panel.pad + panel.header_h;
    paint_preview_and_hint(
        canvas,
        colors,
        small,
        preview_top,
        panel.preview_h,
        panel.footer_h,
        panel.inner_x,
        panel.inner_w,
        panel.qpad,
        paste,
        scale,
    );
}
