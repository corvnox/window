// SPDX-License-Identifier: GPL-3.0-or-later

//! Unit tests for bitmap text dimensions, scaling, and fit truncation.

use super::{render_text, render_text_fit, text_height, text_width};
use corvnox_types::Rgb8;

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
