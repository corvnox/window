// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen glass pass rendering test.

use corvnox_types::Rgb8;

use crate::gpu::compositor::{Compositor, SceneParams};
use crate::gpu::scene::{FrameLayer, FrameView, ViewId};

use super::device::test_device;
use super::readback::read_rgba;

#[test]
fn glass_chrome_composites_over_blurred_scene_when_adapter_available() {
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
    let chrome = [0_u8, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let views = [
        views[0],
        FrameView {
            id: ViewId::new(2),
            pixels: &[],
            rgba: Some(&chrome),
            layer: FrameLayer::Chrome,
            width: 2,
            height: 2,
            x: 0,
            y: 0,
            w: 2,
            h: 2,
            dirty: true,
        },
    ];
    let glass_params = SceneParams {
        glass: true,
        ..params
    };
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    let output = compositor
        .render_scene(&device, &queue, &mut encoder, &views, &glass_params)
        .expect("glass render");
    assert!(output.glass_applied);
    assert!(output.chrome_present);
    queue.submit(Some(encoder.finish()));
    let pixels = read_rgba(&device, &queue, output.texture, 2, 2);
    assert_eq!(pixels[0], [0, 0, 255, 255], "chrome composites over glass");
    let uncovered = pixels[1];
    assert!((uncovered[0] as i16 - 188).abs() <= 2);
    assert!((uncovered[3] as i16 - 128).abs() <= 1);
}
