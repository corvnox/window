// SPDX-License-Identifier: GPL-3.0-or-later

//! Pasted-text preview box and footer hint painting.

use crate::app::state::paint::{Align, Palette, center_y, draw_text};
use crate::ui::{Canvas, PasteConfirmState, UiFont};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_preview_and_hint(
    canvas: &mut Canvas,
    colors: &Palette,
    small: &mut UiFont,
    preview_top: u32,
    preview_h: u32,
    footer_h: u32,
    inner_x: u32,
    inner_w: u32,
    qpad: i32,
    paste: &PasteConfirmState,
    scale: f32,
) {
    canvas.rounded_rect(
        inner_x as f32,
        preview_top as f32,
        inner_w as f32,
        preview_h as f32,
        (8.0 * scale).max(5.0),
        colors.recessed,
    );
    let preview_text = if paste.preview().is_empty() {
        "(empty)"
    } else {
        paste.preview()
    };
    draw_text(
        canvas,
        small,
        preview_text,
        inner_x as i32 + qpad,
        center_y(preview_top as i32 + qpad / 2, preview_h, small),
        colors.fg,
        inner_w.saturating_sub(qpad as u32 * 2),
        Align::Left,
    );
    let hint = "Enter / Y paste    Esc / N cancel";
    let pad = (14.0 * scale).round().max(8.0) as u32;
    let footer_y = preview_top + preview_h + pad;
    draw_text(
        canvas,
        small,
        hint,
        inner_x as i32,
        center_y(footer_y as i32, footer_h, small),
        colors.muted,
        inner_w,
        Align::Center,
    );
}
