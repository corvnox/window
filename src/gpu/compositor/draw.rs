// SPDX-License-Identifier: GPL-3.0-or-later

//! Deferred view draw commands and clipped viewport rendering.

use super::super::scene::cache::ViewCache;
use super::super::scene::{FrameLayer, ViewId};

pub(super) struct DrawCommand {
    pub(super) id: ViewId,
    pub(super) x: u32,
    pub(super) y: u32,
    pub(super) w: u32,
    pub(super) h: u32,
    pub(super) layer: FrameLayer,
}

pub(super) fn draw_view(
    pass: &mut wgpu::RenderPass<'_>,
    cache: &ViewCache,
    draw: &DrawCommand,
    target_width: u32,
    target_height: u32,
) {
    let Some(bind_group) = cache.bind_group(draw.id) else {
        return;
    };
    let Some(max_w) = target_width.checked_sub(draw.x).filter(|&value| value > 0) else {
        return;
    };
    let Some(max_h) = target_height.checked_sub(draw.y).filter(|&value| value > 0) else {
        return;
    };
    let w = draw.w.min(max_w);
    let h = draw.h.min(max_h);
    if w == 0 || h == 0 {
        return;
    }
    pass.set_viewport(draw.x as f32, draw.y as f32, w as f32, h as f32, 0.0, 1.0);
    pass.set_bind_group(0, bind_group, &[]);
    pass.draw(0..6, 0..1);
}
