// SPDX-License-Identifier: GPL-3.0-or-later

//! Renderer image layer construction from graphics placements.

use corvnox_graphics::GraphicsStore;
use corvnox_render::{CellMetrics, ImageLayer};

/// Builds renderer image layers for all active placements, ordered by `z`
/// (stable for equal `z`).
pub(crate) fn image_layers<'a>(
    store: &'a GraphicsStore,
    metrics: CellMetrics,
    scroll_offset: usize,
) -> Vec<ImageLayer<'a>> {
    let mut placements: Vec<&corvnox_graphics::Placement> = store.placements().iter().collect();
    placements.sort_by_key(|placement| placement.z);
    let cell_w = i64::from(metrics.cell_width());
    let cell_h = i64::from(metrics.cell_height());
    let padding = i64::from(metrics.padding());
    let viewport_shift = i64::try_from(scroll_offset)
        .unwrap_or(i64::MAX)
        .saturating_mul(cell_h);
    let mut layers = Vec::with_capacity(placements.len());
    for placement in placements {
        if placement.cols == 0 || placement.rows == 0 {
            continue;
        }
        let Some(image) = store.image(placement.image_id) else {
            continue;
        };
        if image.width == 0 || image.height == 0 {
            continue;
        }
        let dest_x = padding
            .saturating_add(i64::from(placement.col).saturating_mul(cell_w))
            .saturating_add(i64::from(placement.x_offset));
        let dest_y = padding
            .saturating_add(i64::from(placement.row).saturating_mul(cell_h))
            .saturating_add(viewport_shift)
            .saturating_add(i64::from(placement.y_offset));
        let dest_w = i64::from(placement.cols).saturating_mul(cell_w);
        let dest_h = i64::from(placement.rows).saturating_mul(cell_h);
        if dest_w <= 0 || dest_h <= 0 {
            continue;
        }
        let clamp_i32 =
            |value: i64| -> i32 { value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32 };
        let clamp_u32 = |value: i64| -> u32 { value.min(i64::from(u32::MAX)) as u32 };
        layers.push(ImageLayer::new(
            &image.pixels,
            image.width,
            image.height,
            clamp_i32(dest_x),
            clamp_i32(dest_y),
            clamp_u32(dest_w),
            clamp_u32(dest_h),
        ));
    }
    layers
}
