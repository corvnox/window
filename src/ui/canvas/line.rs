// SPDX-License-Identifier: GPL-3.0-or-later

//! Anti-aliased line drawing.

use super::color::Color;
use super::surface::Canvas;

impl Canvas {
    /// Draws an anti-aliased line with rounded caps.
    #[allow(clippy::too_many_arguments)]
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Color) {
        if thickness <= 0.0 || color.a == 0 {
            return;
        }
        let min_x = (x1.min(x2) - thickness).floor() as i32;
        let min_y = (y1.min(y2) - thickness).floor() as i32;
        let max_x = (x1.max(x2) + thickness).ceil() as i32 + 1;
        let max_y = (y1.max(y2) + thickness).ceil() as i32 + 1;
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len_sq = dx * dx + dy * dy;
        let half = thickness / 2.0;
        for py in min_y.max(0)..max_y.min(self.height as i32) {
            for px in min_x.max(0)..max_x.min(self.width as i32) {
                let px = px as f32 + 0.5;
                let py = py as f32 + 0.5;
                let t = if len_sq > 1.0e-6 {
                    (((px - x1) * dx + (py - y1) * dy) / len_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let nx = x1 + t * dx;
                let ny = y1 + t * dy;
                let dist = ((px - nx).powi(2) + (py - ny).powi(2)).sqrt() - half;
                let coverage = (0.5 - dist).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    let alpha = (coverage * 255.0).round() as u8;
                    self.blend_coverage(px as i32, py as i32, color, alpha);
                }
            }
        }
    }
}
