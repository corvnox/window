// SPDX-License-Identifier: GPL-3.0-or-later

//! Minimize, maximize and close glyph drawing for titlebar controls.

use crate::ui::{Canvas, Color, TitlebarButton};

pub(super) fn paint_control_icon(
    canvas: &mut Canvas,
    button: TitlebarButton,
    cx: f32,
    cy: f32,
    size: f32,
    thickness: f32,
    color: Color,
) {
    match button {
        TitlebarButton::Minimize => {
            canvas.line(cx - size, cy, cx + size, cy, thickness, color);
        }
        TitlebarButton::Maximize => {
            canvas.rounded_rect_stroke(
                cx - size,
                cy - size,
                size * 2.0,
                size * 2.0,
                size * 0.35,
                thickness,
                color,
            );
        }
        TitlebarButton::Close => {
            canvas.line(cx - size, cy - size, cx + size, cy + size, thickness, color);
            canvas.line(cx - size, cy + size, cx + size, cy - size, thickness, color);
        }
    }
}
