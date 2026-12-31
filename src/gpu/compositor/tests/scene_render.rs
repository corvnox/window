// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen scene rendering and clean-view upload tests.

use corvnox_types::Rgb8;

use crate::gpu::compositor::{Compositor, SceneParams};
use crate::gpu::scene::{FrameLayer, FrameView, ViewId};

use super::device::test_device;
use super::readback::read_rgba;

#[test]
fn offscreen_compositing_matches_reference_pixels_when_adapter_available() {
    let Some((device, queue)) = test_device() else {
        return;
    };
    let mut compositor = Compositor::new(&device, &queue);
    let content = [
        255_u8, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255,
    ];
    let views = [FrameView {
        id: ViewId::new(1),
        pixels: &[],
        rgba: Some(&content),
        layer: FrameLayer::Content,
        width: 2,
        height: 2,
        x: 0,
        y: 0,
        w: 2,
        h: 2,
        dirty: true,
    }];
    let params = SceneParams {
        width: 2,
        height: 2,
        background: Rgb8::new(255, 255, 255),
        background_alpha: 0.5,
        glass: false,
    };
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    let output = compositor
        .render_scene(&device, &queue, &mut encoder, &views, &params)
        .expect("scene render");
    queue.submit(Some(encoder.finish()));
    let pixels = read_rgba(&device, &queue, output.texture, 2, 2);
    assert_eq!(pixels[0], [255, 0, 0, 255], "opaque text stays opaque");
    assert_eq!(pixels[3], [255, 255, 255, 255], "opaque cell stays opaque");
    let background = pixels[1];
    assert!((background[0] as i16 - 188).abs() <= 2);
    assert!((background[1] as i16 - 188).abs() <= 2);
    assert!((background[2] as i16 - 188).abs() <= 2);
    assert!((background[3] as i16 - 128).abs() <= 1);

    let clean_views = [FrameView {
        dirty: false,
        ..views[0]
    }];
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    let clean_output = compositor
        .render_scene(&device, &queue, &mut encoder, &clean_views, &params)
        .expect("clean scene render");
    queue.submit(Some(encoder.finish()));
    let clean_pixels = read_rgba(&device, &queue, clean_output.texture, 2, 2);
    assert_eq!(clean_pixels, pixels);
}
