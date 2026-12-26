// SPDX-License-Identifier: GPL-3.0-or-later

//! Compact 5x7 built-in bitmap font for tab labels and status chrome.
//!
//! The table is self-contained so UI chrome stays independent of the terminal
//! software renderer's private font. Printable ASCII `0x20..=0x7E` maps to its
//! glyph; every other scalar renders as `?`. Each glyph row stores five pixels
//! in bits `4..=0` (left to right), packed into seven 5-bit rows.

use corvnox_types::Rgb8;

const GLYPH_WIDTH: u32 = 5;
const GLYPH_HEIGHT: u32 = 7;
const GLYPH_ADVANCE: u32 = 6;
const MAX_SCALE: u32 = 8;
const MAX_TEXT_CHARS: usize = 256;
const QUESTION_INDEX: usize = b'?' as usize - 0x20;

#[rustfmt::skip]
const GLYPHS: [u64; 95] = [
    0x000000000, 0x100421084, 0x00000014a, 0x295f57d4a, 0x13c5751e4, 0x4e6820b39, 0x36554524c,
    0x000000084, 0x088842082, 0x208210888, 0x009575480, 0x0084f9080, 0x208400000, 0x0000f8000,
    0x318000000, 0x410820841, 0x3a39ace2e, 0x388421184, 0x7d041062e, 0x78217043e, 0x085f928c2,
    0x3a210fa1f, 0x3a31f4106, 0x21082083f, 0x3a317462e, 0x30417c62e, 0x018c03180, 0x208c03180,
    0x088882082, 0x001f07c00, 0x208208888, 0x10041062e, 0x3a17ade2e, 0x463f8c544, 0x7a31f463e,
    0x3a308422e, 0x72518c65c, 0x7e10f421f, 0x4210f421f, 0x3a31bc22e, 0x4631fc631, 0x38842108e,
    0x324210847, 0x4654c5251, 0x7e1084210, 0x4631ad771, 0x46319d731, 0x3a318c62e, 0x4210f463e,
    0x36558c62e, 0x4654f463e, 0x3a217422e, 0x10842109f, 0x3a318c631, 0x11518c631, 0x4775ac631,
    0x462a22a31, 0x108422a31, 0x7e082083f, 0x39084210e, 0x044222110, 0x38421084e, 0x000004544,
    0x7c0000000, 0x000000088, 0x3e2f0b800, 0x7a318fa10, 0x3a1083800, 0x3e318bc21, 0x3a1f8b800,
    0x210843906, 0x382f8c5c0, 0x46318fa10, 0x388423004, 0x324210802, 0x4a98a4a10, 0x38842108c,
    0x56b5ae800, 0x46318f800, 0x3a318b800, 0x43d18c7c0, 0x05f18c5e0, 0x4210cd800, 0x782e83c00,
    0x190847908, 0x3e318c400, 0x11518c400, 0x2ab58c400, 0x454454400, 0x382f8c620, 0x7d0417c00,
    0x088441082, 0x108421084, 0x208411088, 0x0002aa000,
];

const QUESTION_GLYPH: u64 = GLYPHS[QUESTION_INDEX];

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
    let chars = text.chars().take(MAX_TEXT_CHARS).count();
    line_width(chars, clamp_scale(scale))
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
    let glyphs: Vec<u64> = text.chars().take(MAX_TEXT_CHARS).map(glyph_for).collect();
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
    let chars: Vec<char> = text.chars().take(MAX_TEXT_CHARS).collect();
    if line_width(chars.len(), scale) <= max_width {
        return render_text(text, fg, bg, scale);
    }
    let fit = (max_width / scale).saturating_add(1) / GLYPH_ADVANCE;
    let shown: String = if line_width(3, scale) <= max_width && fit >= 3 {
        let keep = usize::try_from(fit - 3).unwrap_or(0);
        let mut shown: String = chars.iter().take(keep).collect();
        shown.push_str("...");
        shown
    } else {
        let keep = usize::try_from(fit).unwrap_or(0);
        chars.iter().take(keep).collect()
    };
    render_text(&shown, fg, bg, scale)
}

fn clamp_scale(scale: u32) -> u32 {
    scale.clamp(1, MAX_SCALE)
}

fn line_width(chars: usize, scale: u32) -> u32 {
    if chars == 0 {
        return 0;
    }
    u32::try_from(chars)
        .ok()
        .and_then(|chars| chars.checked_mul(GLYPH_ADVANCE))
        .and_then(|value| value.checked_sub(1))
        .and_then(|value| value.checked_mul(scale))
        .unwrap_or(u32::MAX)
}

fn glyph_for(ch: char) -> u64 {
    let code = u32::from(ch);
    if !(0x20..=0x7E).contains(&code) {
        return QUESTION_GLYPH;
    }
    let Ok(index) = usize::try_from(code - 0x20) else {
        return QUESTION_GLYPH;
    };
    GLYPHS.get(index).copied().unwrap_or(QUESTION_GLYPH)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FG: Rgb8 = Rgb8::new(255, 255, 255);
    const BG: Rgb8 = Rgb8::new(0, 0, 0);

    #[test]
    fn dimensions_and_empty_text() {
        let a = render_text("A", FG, BG, 1);
        assert_eq!((a.width, a.height, a.pixels.len()), (5, 7, 35));
        let ab = render_text("AB", FG, BG, 2);
        assert_eq!((ab.width, ab.height), (22, 14));
        assert_eq!(ab.pixels.len(), 22 * 14);
        let empty = render_text("", FG, BG, 3);
        assert_eq!((empty.width, empty.height), (0, 21));
        assert!(empty.pixels.is_empty());
        assert_eq!(text_width("", 2), 0);
    }

    #[test]
    fn printable_ascii_glyphs_draw_foreground_pixels() {
        for code in 0x20_u8..=0x7E {
            let ch = char::from(code);
            let image = render_text(&ch.to_string(), FG, BG, 1);
            assert_eq!((image.width, image.height), (5, 7));
            if ch == ' ' {
                assert!(image.pixels.iter().all(|pixel| *pixel == BG));
            } else {
                assert!(image.pixels.contains(&FG), "{ch:?}");
                assert!(image.pixels.contains(&BG), "{ch:?}");
            }
        }
        assert_eq!(
            render_text("\u{00e9}\u{4e2d}", FG, BG, 1),
            render_text("??", FG, BG, 1)
        );
    }

    #[test]
    fn rendering_is_deterministic_and_scale_clamped() {
        let first = render_text("Tab 1", FG, BG, 1);
        assert_eq!(first, render_text("Tab 1", FG, BG, 1));
        assert_eq!(text_width("A", 0), text_width("A", 1));
        assert_eq!(text_width("A", 9), text_width("A", 8));
        assert_eq!(text_height(0), 7);
        assert_eq!(text_height(99), 56);
        assert_eq!(render_text("A", FG, BG, 100), render_text("A", FG, BG, 8));
    }

    #[test]
    fn long_text_is_capped_and_fit_never_overflows() {
        let long = "A".repeat(1000);
        let capped = render_text(&long, FG, BG, 1);
        assert_eq!(capped.width, text_width(&"A".repeat(256), 1));
        assert_eq!(capped, render_text(&"A".repeat(256), FG, BG, 1));
        assert_eq!(render_text_fit(&long, 40, FG, BG, 1).width, 35);
        let narrow = render_text_fit("Hello", 10, FG, BG, 1);
        assert_eq!((narrow.width, narrow.height), (5, 7));
        assert_eq!(render_text_fit("Hello", 0, FG, BG, 1).width, 0);
        assert_eq!(
            render_text_fit("Hi", 100, FG, BG, 1),
            render_text("Hi", FG, BG, 1)
        );
    }
}
