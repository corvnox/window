// SPDX-License-Identifier: GPL-3.0-or-later

//! Present pass opacity and alpha-mode unit tests.

fn present_pixel(color: [f32; 4], opacity: f32, premultiply: bool) -> [f32; 4] {
    let alpha = (color[3] * opacity).clamp(0.0, 1.0);
    if premultiply {
        return [
            color[0] * opacity,
            color[1] * opacity,
            color[2] * opacity,
            alpha,
        ];
    }
    if color[3] > 0.0001 {
        [
            color[0] / color[3],
            color[1] / color[3],
            color[2] / color[3],
            alpha,
        ]
    } else {
        [0.0, 0.0, 0.0, alpha]
    }
}

#[test]
fn present_pass_applies_global_opacity_and_alpha_mode() {
    let premult = [0.25_f32, 0.125, 0.0, 0.5];
    let premult_out = present_pixel(premult, 0.8, true);
    assert!((premult_out[0] - 0.2).abs() < 1.0e-6);
    assert!((premult_out[1] - 0.1).abs() < 1.0e-6);
    assert!((premult_out[3] - 0.4).abs() < 1.0e-6);

    let straight_out = present_pixel([0.2_f32, 0.1, 0.0, 0.5], 1.0, false);
    assert!((straight_out[0] - 0.4).abs() < 1.0e-6);
    assert!((straight_out[1] - 0.2).abs() < 1.0e-6);
    assert!((straight_out[3] - 0.5).abs() < 1.0e-6);

    let opaque = present_pixel([0.3_f32, 0.3, 0.3, 1.0], 1.0, false);
    assert_eq!(opaque, [0.3, 0.3, 0.3, 1.0]);
}
