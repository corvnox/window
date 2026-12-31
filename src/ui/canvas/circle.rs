// SPDX-License-Identifier: GPL-3.0-or-later

//! Anti-aliased circle drawing.

use super::color::Color;
use super::surface::Canvas;

impl Canvas {
    /// Fills a circle with anti-aliased edges.
    pub fn circle(&mut self, cx: f32, cy: f32, radius: f32, color: Color) {
        if radius <= 0.0 || color.a == 0 {
            return;
        }
        let x0 = (cx - radius - 1.0).floor() as i32;
        let y0 = (cy - radius - 1.0).floor() as i32;
        let x1 = (cx + radius + 2.0).ceil() as i32;
        let y1 = (cy + radius + 2.0).ceil() as i32;
        for py in y0.max(0)..y1.min(self.height as i32) {
            for px in x0.max(0)..x1.min(self.width as i32) {
                let dx = px as f32 + 0.5 - cx;
                let dy = py as f32 + 0.5 - cy;
                let dist = (dx * dx + dy * dy).sqrt() - radius;
                let coverage = (0.5 - dist).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    let alpha = (coverage * 255.0).round() as u8;
                    self.blend_coverage(px, py, color, alpha);
                }
            }
        }
    }
}
