// SPDX-License-Identifier: GPL-3.0-or-later

use crate::effects::runtime::frame::{premultiply, srgb8_to_linear, unpremultiply};

#[test]
fn premultiply_and_unpremultiply_roundtrip_straight_colors() {
    let straight = [0.25_f32, 0.5, 1.0, 0.5];
    let premultiplied = premultiply(straight);
    assert!((premultiplied[0] - 0.125).abs() < 1.0e-6);
    assert!((premultiplied[1] - 0.25).abs() < 1.0e-6);
    assert!((premultiplied[2] - 0.5).abs() < 1.0e-6);
    assert!((premultiplied[3] - 0.5).abs() < 1.0e-6);
    let roundtrip = unpremultiply(premultiplied);
    for (got, want) in roundtrip.iter().zip(straight.iter()) {
        assert!((got - want).abs() < 1.0e-6);
    }
}

#[test]
fn unpremultiply_handles_zero_and_transparent_pixels() {
    assert_eq!(unpremultiply([0.0, 0.0, 0.0, 0.0]), [0.0, 0.0, 0.0, 0.0]);
    assert_eq!(
        unpremultiply([0.5, 0.25, 0.0, 0.0]),
        [0.0, 0.0, 0.0, 0.0],
        "premultiplied colour with zero alpha carries no straight rgb"
    );
    assert_eq!(premultiply([0.8, 0.4, 0.2, 0.0]), [0.0, 0.0, 0.0, 0.0]);
    // Non-finite components are sanitized instead of propagating NaNs.
    assert_eq!(unpremultiply([f32::NAN, 0.0, 0.0, f32::NAN]), [0.0; 4]);
    assert_eq!(
        premultiply([f32::INFINITY, 0.0, 0.0, 0.5]),
        [0.0, 0.0, 0.0, 0.5]
    );
}

#[test]
fn srgb8_to_linear_matches_transfer_function() {
    let white = srgb8_to_linear([255, 255, 255], 1.0);
    for channel in &white[..3] {
        assert!((channel - 1.0).abs() < 1.0e-6);
    }
    assert_eq!(white[3], 1.0);
    let black = srgb8_to_linear([0, 0, 0], 0.5);
    assert_eq!(black, [0.0, 0.0, 0.0, 0.5]);
    let mid = srgb8_to_linear([128, 128, 128], 1.0);
    assert!((mid[0] - 0.215_86).abs() < 1.0e-3);
    assert_eq!(srgb8_to_linear([255, 0, 0], f32::NAN)[3], 1.0);
    assert_eq!(srgb8_to_linear([255, 0, 0], 4.0)[3], 1.0);
}
