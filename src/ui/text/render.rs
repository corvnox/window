// SPDX-License-Identifier: GPL-3.0-or-later

//! Opaque bitmap text rendering and width measurement.

use corvnox_types::Rgb8;
use fonts::graphemes;

use super::glyphs::{
    GLYPH_ADVANCE, GLYPH_HEIGHT, GLYPH_WIDTH, MAX_TEXT_CHARS, clamp_scale, glyph_for_cluster,
    line_width,
};

/// An opaque RGB image produced by [`render_text`] or [`render_text_fit`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiImage {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Row-major pixels, `width * height` entries.
    pub pixels: Vec<Rgb8>,
}

/// Width in pixels of `text` at `scale` (clamped to `1..=8`).
///
/// Text is capped at 256 characters; the final glyph has no trailing gap.
#[must_use]
pub fn text_width(text: &str, scale: u32) -> u32 {
    let clusters = graphemes(text).take(MAX_TEXT_CHARS).count();
    line_width(clusters, clamp_scale(scale))
}

/// Height in pixels of one text line at `scale` (clamped to `1..=8`).
#[must_use]
pub fn text_height(scale: u32) -> u32 {
    GLYPH_HEIGHT * clamp_scale(scale)
}

/// Renders `text` opaquely with `fg` on `bg`.
///
/// `scale` is clamped to `1..=8`; text is capped at 256 characters; empty text
/// yields a zero-width image with the full line height and no pixels.
#[must_use]
pub fn render_text(text: &str, fg: Rgb8, bg: Rgb8, scale: u32) -> UiImage {
    let scale = clamp_scale(scale);
    let glyphs: Vec<u64> = graphemes(text)
        .take(MAX_TEXT_CHARS)
        .map(glyph_for_cluster)
        .collect();
    let width = line_width(glyphs.len(), scale);
    let height = text_height(scale);
    let advance = GLYPH_ADVANCE * scale;
    let mut pixels = Vec::new();
    for y in 0..height {
        let row = y / scale;
        for x in 0..width {
            let glyph = glyphs.get((x / advance) as usize).copied().unwrap_or(0);
            let col = (x % advance) / scale;
            let lit = col < GLYPH_WIDTH && {
                let bits = (glyph >> (row * GLYPH_WIDTH)) & 0x1F;
                bits & (0x10_u64 >> col) != 0
            };
            pixels.push(if lit { fg } else { bg });
        }
    }
    UiImage {
        width,
        height,
        pixels,
    }
}

/// Renders `text` into at most `max_width` pixels, using `...` or clipping.
///
/// Text that fits is rendered unchanged. Otherwise it is truncated with an
/// ASCII ellipsis when three glyphs fit, or simply clipped to whole glyphs;
/// partial glyphs are never drawn. `scale` and the 256-character cap behave
/// like [`render_text`].
#[must_use]
pub fn render_text_fit(text: &str, max_width: u32, fg: Rgb8, bg: Rgb8, scale: u32) -> UiImage {
    let scale = clamp_scale(scale);
    let clusters: Vec<&str> = graphemes(text).take(MAX_TEXT_CHARS).collect();
    if line_width(clusters.len(), scale) <= max_width {
        return render_text(text, fg, bg, scale);
    }
    let fit = (max_width / scale).saturating_add(1) / GLYPH_ADVANCE;
    let mut shown = String::new();
    if line_width(3, scale) <= max_width && fit >= 3 {
        let keep = usize::try_from(fit - 3).unwrap_or(0);
        for cluster in clusters.iter().take(keep) {
            shown.push_str(cluster);
        }
        shown.push_str("...");
    } else {
        let keep = usize::try_from(fit).unwrap_or(0);
        for cluster in clusters.iter().take(keep) {
            shown.push_str(cluster);
        }
    }
    render_text(&shown, fg, bg, scale)
}
