// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip plus button painting.

use crate::panes::Rect;
use crate::ui::Canvas;

use super::palette::Palette;

pub(super) fn paint_new_tab_button(
    canvas: &mut Canvas,
    colors: &Palette,
    button: Rect,
    radius: f32,
    scale: f32,
) {
    if button.width == 0 || button.height == 0 {
        return;
    }
    let x = button.x as f32;
    let y = button.y as f32;
    let w = button.width as f32;
    let h = button.height as f32;
    let r = radius.min(w.min(h) * 0.5);
    canvas.rounded_rect(
        x,
        y,
        w,
        h,
        r,
        colors
            .recessed
            .with_alpha(if colors.light { 140 } else { 170 }),
    );
    canvas.rounded_rect_stroke(x, y, w, h, r, 1.0, colors.hairline.with_alpha(180));
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let arm = (w.min(h) * 0.2).max(2.0);
    let thickness = (1.7 * scale).max(1.3);
    let icon = colors.fg.mix(colors.muted, 30);
    canvas.line(cx - arm, cy, cx + arm, cy, thickness, icon);
    canvas.line(cx, cy - arm, cx, cy + arm, thickness, icon);
}
