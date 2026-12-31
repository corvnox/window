// SPDX-License-Identifier: GPL-3.0-or-later

//! Rounded corner masking.

use super::color::Color;
use super::round_box::sd_round_box;
use super::surface::Canvas;

impl Canvas {
    /// Masks the four rounded corners of `rect` with `mask_color`, clipping a
    /// rectangular underneath (such as a terminal pane surface) to a rounded panel.
    pub fn mask_rounded_corners(
        &mut self,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        radius: u32,
        mask_color: Color,
    ) {
        if radius == 0 || width == 0 || height == 0 {
            return;
        }
        let r = radius.min(width / 2).min(height / 2) as f32;
        let w = width as f32;
        let h = height as f32;
        let xf = x as f32;
        let yf = y as f32;
        let rr = r.ceil() as i32;
        let corners = [
            (x, y),
            (x + width as i32 - rr, y),
            (x, y + height as i32 - rr),
            (x + width as i32 - rr, y + height as i32 - rr),
        ];
        for (cx0, cy0) in corners {
            for py in cy0..cy0 + rr {
                for px in cx0..cx0 + rr {
                    if px < x || py < y || px >= x + width as i32 || py >= y + height as i32 {
                        continue;
                    }
                    let d = sd_round_box(
                        px as f32 + 0.5,
                        py as f32 + 0.5,
                        xf + w / 2.0,
                        yf + h / 2.0,
                        w / 2.0,
                        h / 2.0,
                        r,
                    );
                    let outside = (d + 0.5).clamp(0.0, 1.0);
                    if outside > 0.0 {
                        let alpha = (outside * 255.0).round() as u8;
                        self.blend_coverage(px, py, mask_color, alpha);
                    }
                }
            }
        }
    }
}
