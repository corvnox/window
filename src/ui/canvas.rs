// SPDX-License-Identifier: GPL-3.0-or-later

//! Anti-aliased RGBA software canvas and system-font UI text for modern chrome.

use fonts::FontEngine;

use crate::ui::text::{render_text, text_height};
use corvnox_types::Rgb8;

const BLACK: Rgb8 = Rgb8::new(0, 0, 0);
const WHITE: Rgb8 = Rgb8::new(255, 255, 255);

/// Straight-alpha RGBA color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel (`0` transparent, `255` opaque).
    pub a: u8,
}

impl Color {
    /// Opaque RGB color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Straight RGBA color.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Converts an opaque [`Rgb8`].
    #[must_use]
    pub const fn from_rgb(color: Rgb8) -> Self {
        Self {
            r: color.r,
            g: color.g,
            b: color.b,
            a: 255,
        }
    }

    /// Returns this color with a new alpha.
    #[must_use]
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// Linear blend toward `other` by `percent` (`0..=100` share of `other`).
    #[must_use]
    pub fn mix(self, other: Self, percent: u8) -> Self {
        let p = u16::from(percent.min(100));
        let mix = |a: u8, b: u8| -> u8 {
            let a = u16::from(a);
            let b = u16::from(b);
            u8::try_from((a * (100 - p) + b * p) / 100).unwrap_or(a as u8)
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: mix(self.a, other.a),
        }
    }

    /// Perceived luminance (`0..=255`).
    #[must_use]
    pub const fn luminance(self) -> u16 {
        (self.r as u16 * 299 + self.g as u16 * 587 + self.b as u16 * 114) / 1000
    }

    /// Whether this color is perceptually light.
    #[must_use]
    pub const fn is_light(self) -> bool {
        self.luminance() > 140
    }

    /// Black color.
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// White color.
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    /// Transparent color.
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
}

/// Straight-alpha RGBA software canvas used for one full-window chrome overlay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Canvas {
    /// Allocates a transparent canvas.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let len = usize::try_from(width)
            .ok()
            .and_then(|w| {
                usize::try_from(height)
                    .ok()
                    .and_then(|h| w.checked_mul(h))
                    .and_then(|p| p.checked_mul(4))
            })
            .unwrap_or(4);
        Self {
            width,
            height,
            pixels: vec![0; len],
        }
    }

    /// Canvas width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Canvas height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Straight-alpha RGBA8 pixel buffer, row-major.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.pixels
    }

    /// Returns the pixel at `(x, y)`.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        let index = self.index(x as i32, y as i32)?;
        let p = &self.pixels[index..index + 4];
        Some(Color::rgba(p[0], p[1], p[2], p[3]))
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return None;
        }
        let x = x as usize;
        let y = y as usize;
        Some((y * self.width as usize + x) * 4)
    }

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

    /// Fills a rounded rectangle with anti-aliased edges.
    #[allow(clippy::too_many_arguments)]
    pub fn rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        color: Color,
    ) {
        if width <= 0.0 || height <= 0.0 || color.a == 0 {
            return;
        }
        let r = radius.clamp(0.0, width.min(height) / 2.0);
        if r <= 0.25 {
            self.fill_rect(
                x.round() as i32,
                y.round() as i32,
                width.round() as i32,
                height.round() as i32,
                color,
            );
            return;
        }
        let cx = x + width / 2.0;
        let cy = y + height / 2.0;
        let hx = width / 2.0;
        let hy = height / 2.0;
        let x0 = (x.floor() as i32 - 1).max(0);
        let y0 = (y.floor() as i32 - 1).max(0);
        let x1 = (x + width).ceil() as i32 + 1;
        let y1 = (y + height).ceil() as i32 + 1;
        for py in y0..y1.min(self.height as i32) {
            for px in x0..x1.min(self.width as i32) {
                let d = sd_round_box(px as f32 + 0.5, py as f32 + 0.5, cx, cy, hx, hy, r);
                let coverage = (0.5 - d).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    let alpha = (coverage * 255.0).round() as u8;
                    self.blend_coverage(px, py, color, alpha);
                }
            }
        }
    }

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

    /// Draws a soft rounded drop shadow behind a rectangle.
    #[allow(clippy::too_many_arguments)]
    pub fn shadow(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        blur: f32,
        color: Color,
    ) {
        if blur <= 0.0 || color.a == 0 {
            return;
        }
        let r = radius.clamp(0.0, width.min(height) / 2.0);
        let cx = x + width / 2.0;
        let cy = y + height / 2.0;
        let hx = width / 2.0;
        let hy = height / 2.0;
        let x0 = (x.floor() as i32 - blur.ceil() as i32).max(0);
        let y0 = (y.floor() as i32 - blur.ceil() as i32).max(0);
        let x1 = ((x + width).ceil() as i32 + blur.ceil() as i32 + 1).min(self.width as i32);
        let y1 = ((y + height).ceil() as i32 + blur.ceil() as i32 + 1).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                let d = sd_round_box(px as f32 + 0.5, py as f32 + 0.5, cx, cy, hx, hy, r);
                if d <= 0.0 || d >= blur {
                    continue;
                }
                let t = 1.0 - d / blur;
                let factor = t * t;
                if factor > 0.0 {
                    let alpha = (factor * 255.0).round() as u8;
                    self.blend_coverage(px, py, color, alpha);
                }
            }
        }
    }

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

    /// Draws anti-aliased UI text with the system font, clipped to `max_width`.
    ///
    /// Returns the drawn advance width in pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        font: &mut UiFont,
        text: &str,
        x: i32,
        y_top: i32,
        color: Color,
        max_width: u32,
    ) -> u32 {
        font.draw(self, text, x, y_top, color, max_width)
    }
}

fn sd_round_box(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hx - r);
    let qy = (py - cy).abs() - (hy - r);
    let ax = qx.max(0.0);
    let ay = qy.max(0.0);
    (ax * ax + ay * ay).sqrt() + qx.max(qy).min(0.0) - r
}

/// System proportional UI font with graceful bitmap fallback.
pub struct UiFont {
    engine: Option<FontEngine>,
    px_size: f32,
    fallback_scale: u32,
    ascent: u32,
    height: u32,
}

impl UiFont {
    /// Loads the best system sans-serif UI font at `px_logical * scale`.
    #[must_use]
    pub fn system(px_logical: f32, scale: f64) -> Self {
        let scale_ok = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let px = (f64::from(px_logical) * scale_ok).clamp(7.0, 72.0) as f32;
        let engine = FontEngine::system_ui(px).ok();
        let (ascent, height) = match &engine {
            Some(font) => {
                let metrics = font.metrics();
                (
                    metrics.ascent,
                    metrics.ascent + metrics.descent + metrics.line_gap,
                )
            }
            None => {
                let fallback = (px / 8.0).round().clamp(1.0, 3.0) as u32;
                (text_height(fallback), text_height(fallback))
            }
        };
        Self {
            engine,
            px_size: px,
            fallback_scale: (px / 8.0).round().clamp(1.0, 3.0) as u32,
            ascent,
            height: height.max(1),
        }
    }

    /// Line height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Baseline offset from the top of a line.
    #[must_use]
    pub const fn ascent(&self) -> u32 {
        self.ascent
    }

    /// Returns the loaded pixel size.
    #[must_use]
    pub const fn px_size(&self) -> f32 {
        self.px_size
    }

    /// Returns the primary font path when a system font is loaded.
    #[must_use]
    pub fn primary_path(&self) -> Option<&std::path::Path> {
        self.engine.as_ref().map(|font| font.primary_path())
    }

    /// Measures the advance width of one line of `text`.
    pub fn measure(&mut self, text: &str) -> u32 {
        let Some(engine) = self.engine.as_mut() else {
            return text.chars().take(256).count() as u32 * 6 * self.fallback_scale;
        };
        let mut pen = 0.0_f32;
        for ch in text.chars().take(256) {
            if ch == '\n' {
                break;
            }
            if let Some(glyph) = engine.glyph(ch) {
                pen += glyph.advance;
            }
        }
        pen.round().max(0.0) as u32
    }

    /// Draws a line of text and returns its advance width.
    pub fn draw(
        &mut self,
        canvas: &mut Canvas,
        text: &str,
        x: i32,
        y_top: i32,
        color: Color,
        max_width: u32,
    ) -> u32 {
        if text.is_empty() || max_width == 0 || color.a == 0 {
            return 0;
        }
        let Some(engine) = self.engine.as_mut() else {
            return self.draw_fallback(canvas, text, x, y_top, color, max_width);
        };
        let metrics = engine.metrics();
        let baseline = y_top + metrics.ascent as i32;
        let max_x = x.saturating_add(max_width as i32);
        let mut pen = x as f32;
        for ch in text.chars().take(256) {
            if ch == '\n' {
                break;
            }
            let Some(glyph) = engine.glyph(ch) else {
                continue;
            };
            let advance = glyph.advance.max(0.0);
            let gx0 = pen.round() as i32 + glyph.left;
            let gy0 = baseline + glyph.top;
            for gy in 0..glyph.height {
                for gx in 0..glyph.width {
                    let idx = (gy * glyph.width + gx) as usize;
                    let coverage = glyph.coverage.get(idx).copied().unwrap_or(0);
                    if coverage == 0 {
                        continue;
                    }
                    let px = gx0 + gx as i32;
                    if px < x || px >= max_x {
                        continue;
                    }
                    canvas.blend_coverage(px, gy0 + gy as i32, color, coverage);
                }
            }
            pen += advance;
            if pen >= max_x as f32 {
                break;
            }
        }
        (pen - x as f32).round().max(0.0) as u32
    }

    fn draw_fallback(
        &mut self,
        canvas: &mut Canvas,
        text: &str,
        x: i32,
        y_top: i32,
        color: Color,
        max_width: u32,
    ) -> u32 {
        let image = render_text(text, WHITE, BLACK, self.fallback_scale);
        for py in 0..image.height {
            for px in 0..image.width {
                let idx = (py * image.width + px) as usize;
                if image.pixels.get(idx).copied() == Some(WHITE) && px < max_width {
                    canvas.blend_pixel(x + px as i32, y_top + py as i32, color);
                }
            }
        }
        image.width.min(max_width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_rect_and_alpha_blend_are_correct() {
        let mut canvas = Canvas::new(4, 4);
        canvas.fill_rect(0, 0, 4, 4, Color::rgb(0, 0, 0));
        canvas.fill_rect(0, 0, 2, 2, Color::rgba(255, 255, 255, 128));
        let pixel = canvas.pixel(0, 0).expect("pixel");
        assert!(pixel.r > 120 && pixel.r < 136);
        assert_eq!(pixel.a, 255);
        assert_eq!(canvas.pixel(3, 3), Some(Color::rgb(0, 0, 0)));
        assert_eq!(canvas.pixel(9, 9), None);
    }

    #[test]
    fn rounded_rect_masks_corners_and_blends_edges() {
        let mut canvas = Canvas::new(20, 20);
        canvas.fill_rect(0, 0, 20, 20, Color::rgb(0, 0, 0));
        canvas.rounded_rect(2.0, 2.0, 16.0, 16.0, 6.0, Color::rgb(255, 0, 0));
        // Center opaque red.
        assert_eq!(canvas.pixel(10, 10), Some(Color::rgb(255, 0, 0)));
        // Extreme corner untouched (outside radius).
        assert_eq!(canvas.pixel(2, 2), Some(Color::rgb(0, 0, 0)));
        // Inside near edge is opaque red.
        assert_eq!(canvas.pixel(10, 3), Some(Color::rgb(255, 0, 0)));
    }

    #[test]
    fn rounded_corner_mask_rounds_square_pixels() {
        let mut canvas = Canvas::new(10, 10);
        canvas.fill_rect(0, 0, 10, 10, Color::rgb(255, 255, 255));
        let mask = Color::rgb(0, 0, 0);
        canvas.mask_rounded_corners(0, 0, 10, 10, 4, mask);
        assert_eq!(canvas.pixel(0, 0), Some(Color::rgb(0, 0, 0)));
        assert_eq!(canvas.pixel(5, 5), Some(Color::rgb(255, 255, 255)));
    }

    #[test]
    fn circle_line_and_stroke_draw_ink() {
        let mut canvas = Canvas::new(32, 32);
        canvas.circle(16.0, 16.0, 8.0, Color::rgb(40, 200, 64));
        assert_eq!(canvas.pixel(16, 16), Some(Color::rgb(40, 200, 64)));
        let mut lines = Canvas::new(32, 32);
        lines.line(4.0, 4.0, 28.0, 28.0, 2.0, Color::rgb(255, 255, 255));
        assert!(lines.pixel(16, 16).expect("pixel").r > 200);
        let mut stroke = Canvas::new(24, 24);
        stroke.rounded_rect_stroke(2.0, 2.0, 20.0, 20.0, 5.0, 1.0, Color::WHITE);
        assert_eq!(stroke.pixel(12, 12), Some(Color::TRANSPARENT));
        assert!(stroke.pixel(12, 2).expect("edge").a > 0);
    }

    #[test]
    fn system_ui_font_measures_and_draws_text() {
        let mut font = UiFont::system(13.0, 1.0);
        assert!(font.height() >= 7);
        let width = font.measure("Hello");
        assert!(width > 0);
        let mut canvas = Canvas::new(200, 30);
        let drawn = canvas.text(&mut font, "Hello", 4, 4, Color::rgb(255, 255, 255), 180);
        assert!(drawn > 0);
        let ink = canvas
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] > 0 && pixel[0] > 0);
        assert!(ink);
        let _ = font.primary_path();
    }
}
