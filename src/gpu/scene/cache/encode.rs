// SPDX-License-Identifier: GPL-3.0-or-later

//! RGB-to-opaque-RGBA conversion for view staging.

use corvnox_types::Rgb8;

pub(super) fn encode_rgba(pixels: &[Rgb8], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(pixels.len().saturating_mul(4));
    for pixel in pixels {
        out.extend_from_slice(&[pixel.r, pixel.g, pixel.b, 0xff]);
    }
}
