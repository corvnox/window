// SPDX-License-Identifier: GPL-3.0-or-later

//! Measured text dimensions.

use super::super::glyphs::{GLYPH_HEIGHT, MAX_TEXT_CHARS, clamp_scale, line_width};
use fonts::graphemes;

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
