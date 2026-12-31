// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Canvas, Color};

#[test]
fn fill_rect_and_alpha_blend_are_correct() {
    let mut canvas = Canvas::new(4, 4);
    canvas.fill_rect(0, 0, 4, 4, Color::rgb(0, 0, 0));
    canvas.fill_rect(0, 0, 2, 2, Color::rgba(255, 255, 255, 128));
    let pixel = canvas.pixel(0, 0).expect("pixel");
    assert!(pixel.r > 120 && pixel.r < 136);
    assert_eq!(pixel.a, 255);
    assert_eq!(canvas.pixel(3, 3), Some(Color::rgb(0, 0, 0)));
    assert_eq!(canvas.pixel(9, 9), None);
}

#[test]
fn rounded_rect_masks_corners_and_blends_edges() {
    let mut canvas = Canvas::new(20, 20);
    canvas.fill_rect(0, 0, 20, 20, Color::rgb(0, 0, 0));
    canvas.rounded_rect(2.0, 2.0, 16.0, 16.0, 6.0, Color::rgb(255, 0, 0));
    // Center opaque red.
    assert_eq!(canvas.pixel(10, 10), Some(Color::rgb(255, 0, 0)));
    // Extreme corner untouched (outside radius).
    assert_eq!(canvas.pixel(2, 2), Some(Color::rgb(0, 0, 0)));
    // Inside near edge is opaque red.
    assert_eq!(canvas.pixel(10, 3), Some(Color::rgb(255, 0, 0)));
}

#[test]
fn rounded_corner_mask_rounds_square_pixels() {
    let mut canvas = Canvas::new(10, 10);
    canvas.fill_rect(0, 0, 10, 10, Color::rgb(255, 255, 255));
    let mask = Color::rgb(0, 0, 0);
    canvas.mask_rounded_corners(0, 0, 10, 10, 4, mask);
    assert_eq!(canvas.pixel(0, 0), Some(Color::rgb(0, 0, 0)));
    assert_eq!(canvas.pixel(5, 5), Some(Color::rgb(255, 255, 255)));
}

#[test]
fn circle_line_and_stroke_draw_ink() {
    let mut canvas = Canvas::new(32, 32);
    canvas.circle(16.0, 16.0, 8.0, Color::rgb(40, 200, 64));
    assert_eq!(canvas.pixel(16, 16), Some(Color::rgb(40, 200, 64)));
    let mut lines = Canvas::new(32, 32);
    lines.line(4.0, 4.0, 28.0, 28.0, 2.0, Color::rgb(255, 255, 255));
    assert!(lines.pixel(16, 16).expect("pixel").r > 200);
    let mut stroke = Canvas::new(24, 24);
    stroke.rounded_rect_stroke(2.0, 2.0, 20.0, 20.0, 5.0, 1.0, Color::WHITE);
    assert_eq!(stroke.pixel(12, 12), Some(Color::TRANSPARENT));
    assert!(stroke.pixel(12, 2).expect("edge").a > 0);
}
