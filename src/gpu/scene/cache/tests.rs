// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for view encoding and frame validation.

use corvnox_types::Rgb8;

use crate::gpu::{FrameLayer, FrameView, ViewId};

use super::encode::encode_rgba;
use super::{is_visible, validate_view};

fn frame<'a>(id: u64, pixels: &'a [Rgb8], dirty: bool) -> FrameView<'a> {
    FrameView {
        id: ViewId::new(id),
        pixels,
        rgba: None,
        layer: FrameLayer::Content,
        width: 2,
        height: 2,
        x: 0,
        y: 0,
        w: 10,
        h: 10,
        dirty,
    }
}

#[test]
fn encode_rgba_reuses_buffer_and_sets_opaque_alpha() {
    let mut out = Vec::new();
    encode_rgba(&[Rgb8::new(1, 2, 3), Rgb8::new(250, 251, 252)], &mut out);
    assert_eq!(out, [1, 2, 3, 0xff, 250, 251, 252, 0xff]);
    let capacity = out.capacity();
    encode_rgba(&[Rgb8::new(9, 8, 7)], &mut out);
    assert_eq!(out, [9, 8, 7, 0xff]);
    assert!(out.capacity() >= capacity);
}

#[test]
fn validation_skips_hidden_views_and_rejects_mismatched_pixels() {
    let pixels = [Rgb8::new(0, 0, 0); 4];
    let hidden = FrameView {
        id: ViewId::new(1),
        pixels: &[],
        rgba: None,
        layer: FrameLayer::Chrome,
        width: 0,
        height: 0,
        x: 0,
        y: 0,
        w: 10,
        h: 10,
        dirty: true,
    };
    assert!(!is_visible(&hidden));
    assert!(validate_view(&hidden).is_ok());
    let good = frame(2, &pixels, true);
    assert!(validate_view(&good).is_ok());
    let bad = FrameView {
        pixels: &pixels[..3],
        ..good
    };
    assert!(validate_view(&bad).is_err());
    let bad_rgba = FrameView {
        rgba: Some(&[0_u8; 12]),
        ..good
    };
    assert!(validate_view(&bad_rgba).is_err());
    let good_rgba = FrameView {
        rgba: Some(&[0_u8; 16]),
        ..good
    };
    assert!(validate_view(&good_rgba).is_ok());
    assert!(is_visible(&frame(4, &pixels, true)));
}
