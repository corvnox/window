// SPDX-License-Identifier: GPL-3.0-or-later

//! Background color linearization tests.

use corvnox_types::Rgb8;

use super::super::color::{premultiplied_background, srgb_to_linear_channel};

#[test]
fn premultiplied_background_linearizes_and_scales_by_alpha() {
    let white = premultiplied_background(Rgb8::new(255, 255, 255), 0.5);
    assert!((white.r - 0.5).abs() < 1.0e-6);
    assert!((white.g - 0.5).abs() < 1.0e-6);
    assert!((white.b - 0.5).abs() < 1.0e-6);
    assert!((white.a - 0.5).abs() < 1.0e-6);

    let transparent = premultiplied_background(Rgb8::new(200, 100, 50), 0.0);
    assert_eq!(transparent.r, 0.0);
    assert_eq!(transparent.a, 0.0);

    let mid = premultiplied_background(Rgb8::new(128, 128, 128), 1.0);
    assert!((mid.r - f64::from(srgb_to_linear_channel(128))).abs() < 1.0e-6);
    assert!((mid.a - 1.0).abs() < 1.0e-6);

    let nan = premultiplied_background(Rgb8::new(255, 255, 255), f32::NAN);
    assert!((nan.a - 1.0).abs() < 1.0e-6);
}
