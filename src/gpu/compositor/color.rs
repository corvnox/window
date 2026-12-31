// SPDX-License-Identifier: GPL-3.0-or-later

//! Linear-light background color conversion for scene clears.

use corvnox_types::Rgb8;

/// Converts an sRGB channel to linear light for offscreen clear values.
#[must_use]
pub(crate) fn srgb_to_linear_channel(value: u8) -> f32 {
    let c = f32::from(value) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Builds the premultiplied linear clear color for the scene target.
#[must_use]
pub(crate) fn premultiplied_background(color: Rgb8, alpha: f32) -> wgpu::Color {
    let a = if alpha.is_finite() {
        f64::from(alpha.clamp(0.0, 1.0))
    } else {
        1.0
    };
    wgpu::Color {
        r: f64::from(srgb_to_linear_channel(color.r)) * a,
        g: f64::from(srgb_to_linear_channel(color.g)) * a,
        b: f64::from(srgb_to_linear_channel(color.b)) * a,
        a,
    }
}
