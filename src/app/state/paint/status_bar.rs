// SPDX-License-Identifier: GPL-3.0-or-later

//! Status bar strip and status text painting.

use crate::panes::Rect;
use crate::ui::{Canvas, UiFont};

use super::palette::Palette;
use super::text::{Align, center_y, draw_text};

pub(super) fn paint_status_bar(
    canvas: &mut Canvas,
    colors: &Palette,
    small: &mut UiFont,
    bar: Rect,
    text: &str,
    scale: f32,
) {
    let x = bar.x as i32;
    let y = bar.y as i32;
    let w = bar.width as i32;
    let h = bar.height as i32;
    canvas.fill_rect(x, y, w, h, colors.chrome_bg.mix(colors.panel, 30));
    canvas.fill_rect(x, y, w, 1, colors.hairline.with_alpha(120));
    let pad = (10.0 * scale).round().max(6.0) as u32;
    if bar.width > pad * 2 {
        let text_y = center_y(y, bar.height, small);
        draw_text(
            canvas,
            small,
            text,
            x + pad as i32,
            text_y,
            colors.muted,
            bar.width - pad * 2,
            Align::Left,
        );
    }
}
