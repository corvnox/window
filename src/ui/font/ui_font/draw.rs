// SPDX-License-Identifier: GPL-3.0-or-later

//! UI text drawing and bitmap fallback.

use corvnox_types::Rgb8;
use fonts::graphemes;

use crate::ui::canvas::{Canvas, Color};
use crate::ui::text::render_text;

use super::model::{MAX_UI_CLUSTERS, UiFont};

const BLACK: Rgb8 = Rgb8::new(0, 0, 0);
const WHITE: Rgb8 = Rgb8::new(255, 255, 255);

impl UiFont {
    /// Draws a line of text and returns its advance width.
    ///
    /// Clusters are shaped through the same `FontEngine` pipeline as terminal
    /// cells. Each cluster is placed at an integer snapped pen position on the
    /// integer baseline; full glyph bitmaps are composited without clipping to
    /// the cell box (only the requested `max_width` is enforced).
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
        let baseline = y_top + engine.metrics().ascent as i32;
        let max_x = x.saturating_add(max_width as i32);
        let mut pen = x as f32;
        for (count, cluster) in graphemes(text).enumerate() {
            if count >= MAX_UI_CLUSTERS || cluster.starts_with(['\n', '\r']) {
                break;
            }
            let Some(glyph) = engine.glyph_cluster(cluster) else {
                continue;
            };
            let origin_x = pen.round() as i32;
            if origin_x >= max_x {
                break;
            }
            let gx0 = origin_x + glyph.left;
            let gy0 = baseline + glyph.top;
            for gy in 0..glyph.height {
                for gx in 0..glyph.width {
                    let idx = (gy * glyph.width + gx) as usize;
                    let coverage = glyph.coverage.get(idx).copied().unwrap_or(0);
                    if coverage == 0 {
                        continue;
                    }
                    let px = gx0 + gx as i32;
                    if px >= max_x {
                        continue;
                    }
                    canvas.blend_coverage(px, gy0 + gy as i32, color, coverage);
                }
            }
            pen += glyph.advance.max(0.0);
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
