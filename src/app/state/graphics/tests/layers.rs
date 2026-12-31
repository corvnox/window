// SPDX-License-Identifier: GPL-3.0-or-later

//! Image layer ordering and scroll offset tests.

use corvnox_graphics::GraphicsPayload;
use corvnox_render::CellMetrics;

use super::super::{image_layers, new_store};
use super::support::{base64, png_bytes};

#[test]
fn builds_layers_in_z_order_and_clamps_geometry() {
    let mut store = new_store();
    let png = png_bytes();
    let payload = format!("File=inline=1:{}", base64(&png));
    let outcome = store.handle(GraphicsPayload::Iterm2 {
        payload: payload.as_bytes(),
        row: 2,
        col: 3,
    });
    assert!(outcome.changed);
    store.set_cell_size(10, 20);
    let metrics = CellMetrics::new(10, 20, 4).expect("metrics");
    let layers = image_layers(&store, metrics, 0);
    assert_eq!(layers.len(), 1);
    assert_eq!((layers[0].dest_x, layers[0].dest_y), (34, 44));
    assert_eq!((layers[0].width, layers[0].height), (1, 1));
    assert_eq!(&layers[0].pixels[..4], &[255, 0, 0, 255]);
}

#[test]
fn scroll_offset_shifts_image_layers_with_viewport() {
    let mut store = new_store();
    let png = png_bytes();
    let payload = format!("File=inline=1:{}", base64(&png));
    assert!(
        store
            .handle(GraphicsPayload::Iterm2 {
                payload: payload.as_bytes(),
                row: 2,
                col: 3,
            })
            .changed
    );
    store.set_cell_size(10, 20);
    let metrics = CellMetrics::new(10, 20, 4).expect("metrics");
    let base = image_layers(&store, metrics, 0);
    let scrolled = image_layers(&store, metrics, 2);
    assert_eq!((base[0].dest_x, base[0].dest_y), (34, 44));
    assert_eq!(scrolled[0].dest_y, 84);
    assert_eq!(scrolled[0].dest_x, 34);
}
