// SPDX-License-Identifier: GPL-3.0-or-later

//! Glass mixture formula test mirroring the glass shader.

#[test]
fn glass_mix_keeps_terminal_sharp_and_blurs_under_chrome() {
    let sharp = [0.8_f32, 0.2, 0.1, 1.0];
    let blurred = [0.5_f32, 0.5, 0.5, 0.5];
    let opaque_chrome = [0.1_f32, 0.1, 0.8, 1.0];
    let no_chrome = [0.0_f32, 0.0, 0.0, 0.0];

    let glass_pixel = |chrome: [f32; 4]| -> [f32; 4] {
        let coverage = chrome[3];
        let mut out = [0.0_f32; 4];
        for i in 0..4 {
            let backdrop = sharp[i] * (1.0 - coverage) + blurred[i] * coverage;
            out[i] = chrome[i] + backdrop * (1.0 - coverage);
        }
        out
    };

    let sharp_only = glass_pixel(no_chrome);
    assert_eq!(sharp_only, sharp);

    let under_chrome = glass_pixel(opaque_chrome);
    assert_eq!(under_chrome, opaque_chrome);

    let half_chrome = [0.2_f32, 0.0, 0.4, 0.5];
    let out = glass_pixel(half_chrome);
    for i in 0..4 {
        let backdrop = sharp[i] * 0.5 + blurred[i] * 0.5;
        assert!((out[i] - (half_chrome[i] + backdrop * 0.5)).abs() < 1.0e-6);
    }
}
