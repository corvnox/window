// SPDX-License-Identifier: GPL-3.0-or-later

//! Rounded rectangle stroke drawing.

use super::color::Color;
use super::round_box::sd_round_box;
use super::surface::Canvas;

impl Canvas {
    /// Draws an anti-aliased rounded rectangle outline centered on the edge.
    #[allow(clippy::too_many_arguments)]
    pub fn rounded_rect_stroke(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        thickness: f32,
        color: Color,
    ) {
        if width <= 0.0 || height <= 0.0 || thickness <= 0.0 || color.a == 0 {
            return;
        }
        let r = radius.clamp(0.0, width.min(height) / 2.0);
        let cx = x + width / 2.0;
        let cy = y + height / 2.0;
        let hx = width / 2.0;
        let hy = height / 2.0;
        let half = thickness / 2.0;
        let x0 = (x.floor() as i32 - 2).max(0);
        let y0 = (y.floor() as i32 - 2).max(0);
        let x1 = ((x + width).ceil() as i32 + 2).min(self.width as i32);
        let y1 = ((y + height).ceil() as i32 + 2).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                let d = sd_round_box(px as f32 + 0.5, py as f32 + 0.5, cx, cy, hx, hy, r);
                let outer = (0.5 + half - d).clamp(0.0, 1.0);
                let inner = (0.5 - half - d).clamp(0.0, 1.0);
                let coverage = (outer - inner).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    let alpha = (coverage * 255.0).round() as u8;
                    self.blend_coverage(px, py, color, alpha);
                }
            }
        }
    }
}
