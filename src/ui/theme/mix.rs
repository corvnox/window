// SPDX-License-Identifier: GPL-3.0-or-later

//! Linear color blending for theme tokens.

use corvnox_render::Rgb8;

/// Linear blend of two RGB colors: `percent_b` is the share of `b` (0..=100).
#[must_use]
pub fn mix(a: Rgb8, b: Rgb8, percent_b: u8) -> Rgb8 {
    let p = u16::from(percent_b.min(100));
    let mix = |x: u8, y: u8| -> u8 {
        let x = u16::from(x);
        let y = u16::from(y);
        u8::try_from((x * (100 - p) + y * p) / 100).unwrap_or(x as u8)
    };
    Rgb8::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
}
