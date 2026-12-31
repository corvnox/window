// SPDX-License-Identifier: GPL-3.0-or-later

//! Colour-space conversions and alpha premultiplication.

/// Converts an sRGB 8-bit colour and linear alpha into the linear RGBA space
/// used by the offscreen scene/effect targets (`Rgba8UnormSrgb`).
#[must_use]
pub fn srgb8_to_linear(color: [u8; 3], alpha: f32) -> [f32; 4] {
    let channel = |value: u8| -> f32 {
        let c = f32::from(value) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let alpha = if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    };
    [
        channel(color[0]),
        channel(color[1]),
        channel(color[2]),
        alpha,
    ]
}

/// Converts premultiplied RGBA to straight RGBA (matches `fx_unpremultiply`).
#[must_use]
pub fn unpremultiply(color: [f32; 4]) -> [f32; 4] {
    let alpha = if color[3].is_finite() {
        color[3].clamp(0.0, 1.0)
    } else {
        0.0
    };
    if alpha > 0.0001 {
        [color[0] / alpha, color[1] / alpha, color[2] / alpha, alpha]
    } else {
        [0.0, 0.0, 0.0, alpha]
    }
}

/// Converts straight RGBA to premultiplied RGBA (matches `fx_premultiply`).
#[must_use]
pub fn premultiply(color: [f32; 4]) -> [f32; 4] {
    let alpha = if color[3].is_finite() {
        color[3].clamp(0.0, 1.0)
    } else {
        0.0
    };
    let component = |value: f32| {
        if value.is_finite() {
            value.max(0.0) * alpha
        } else {
            0.0
        }
    };
    [
        component(color[0]),
        component(color[1]),
        component(color[2]),
        alpha,
    ]
}
