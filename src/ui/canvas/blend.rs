// SPDX-License-Identifier: GPL-3.0-or-later

//! Pixel blending and rectangle filling.

use super::color::Color;
use super::surface::Canvas;

impl Canvas {
    /// Alpha-blends `color` over the pixel at `(x, y)` (straight alpha).
    pub fn blend_pixel(&mut self, x: i32, y: i32, color: Color) {
        if color.a == 0 {
            return;
        }
        let Some(index) = self.index(x, y) else {
            return;
        };
        if color.a == 255 {
            self.pixels[index] = color.r;
            self.pixels[index + 1] = color.g;
            self.pixels[index + 2] = color.b;
            self.pixels[index + 3] = 255;
            return;
        }
        let sa = u32::from(color.a);
        let dst = &mut self.pixels[index..index + 4];
        let da = u32::from(dst[3]);
        let dst_weight = da * (255 - sa) / 255;
        let out_a = sa + dst_weight;
        if out_a == 0 {
            return;
        }
        let channel = |src: u8, dst: u8| -> u8 {
            let value = (u32::from(src) * sa + u32::from(dst) * dst_weight) / out_a;
            u8::try_from(value).unwrap_or(0)
        };
        dst[0] = channel(color.r, dst[0]);
        dst[1] = channel(color.g, dst[1]);
        dst[2] = channel(color.b, dst[2]);
        dst[3] = u8::try_from(out_a).unwrap_or(255);
    }

    /// Blends `color` with an 8-bit coverage multiplier.
    pub fn blend_coverage(&mut self, x: i32, y: i32, color: Color, coverage: u8) {
        if coverage == 0 || color.a == 0 {
            return;
        }
        let a = (u32::from(color.a) * u32::from(coverage) / 255) as u8;
        self.blend_pixel(x, y, color.with_alpha(a));
    }

    /// Fills an axis-aligned rectangle (clipped to the canvas).
    pub fn fill_rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: Color) {
        if width <= 0 || height <= 0 || color.a == 0 {
            return;
        }
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = x.saturating_add(width).min(self.width as i32);
        let y1 = y.saturating_add(height).min(self.height as i32);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        if color.a == 255 {
            for py in y0..y1 {
                let start = ((py as usize) * (self.width as usize) + x0 as usize) * 4;
                for px in x0..x1 {
                    let idx = start + (px as usize - x0 as usize) * 4;
                    self.pixels[idx] = color.r;
                    self.pixels[idx + 1] = color.g;
                    self.pixels[idx + 2] = color.b;
                    self.pixels[idx + 3] = 255;
                }
            }
            return;
        }
        for py in y0..y1 {
            for px in x0..x1 {
                self.blend_pixel(px, py, color);
            }
        }
    }
}
