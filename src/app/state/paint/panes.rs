// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane backdrop, rounded masks, borders and focus ring painting.

use crate::app::state::render::PaneItem;
use crate::ui::{Canvas, ChromeGeometry, Color};

use super::palette::Palette;

pub(super) fn paint_panes(
    canvas: &mut Canvas,
    colors: &Palette,
    panes: &[PaneItem],
    scale: f32,
    base_bg: Color,
    chrome: &ChromeGeometry,
) {
    let radius_f = (8.0 * scale).round().max(2.0);
    let radius = radius_f as u32;
    for pane in panes {
        let x = pane.inner.x as f32;
        let y = pane.inner.y as f32;
        let w = pane.inner.width as f32;
        let h = pane.inner.height as f32;
        if w <= 2.0 || h <= 2.0 {
            continue;
        }
        if chrome.focus_ring || chrome.pane_border > 0 {
            canvas.shadow(
                x,
                y + 3.0 * scale,
                w,
                h,
                radius_f,
                12.0 * scale,
                colors.shadow,
            );
        }
        canvas.mask_rounded_corners(
            pane.inner.x as i32,
            pane.inner.y as i32,
            pane.inner.width,
            pane.inner.height,
            radius,
            base_bg,
        );
        if pane.active && chrome.focus_ring {
            canvas.rounded_rect_stroke(
                x - 2.0 * scale,
                y - 2.0 * scale,
                w + 4.0 * scale,
                h + 4.0 * scale,
                radius_f + 2.0 * scale,
                (3.5 * scale).max(2.5),
                colors.accent.with_alpha(28),
            );
            canvas.rounded_rect_stroke(
                x,
                y,
                w,
                h,
                radius_f,
                (1.2 * scale).max(1.0),
                colors.accent.with_alpha(200),
            );
        } else if chrome.pane_border > 0 {
            canvas.rounded_rect_stroke(
                x,
                y,
                w,
                h,
                radius_f,
                chrome.pane_border as f32,
                colors.hairline.with_alpha(150),
            );
        }
    }
}
