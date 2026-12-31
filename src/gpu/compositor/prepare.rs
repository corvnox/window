// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-frame view upload and target sizing before scene passes.

use super::super::scene::{FrameLayer, FrameView, is_visible};
use super::draw::DrawCommand;
use super::state::Compositor;
use super::target::ensure_target;

impl Compositor {
    pub(super) fn upload_views(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        views: &[FrameView<'_>],
    ) -> bool {
        self.draws.clear();
        let frame_index = self.frame_index;
        let mut any_chrome = false;
        for view in views {
            if !is_visible(view) {
                continue;
            }
            self.cache.upload(
                device,
                queue,
                &self.texture_layout,
                &self.nearest_sampler,
                view,
                frame_index,
            );
            self.draws.push(DrawCommand {
                id: view.id,
                x: view.x,
                y: view.y,
                w: view.w,
                h: view.h,
                layer: view.layer,
            });
            any_chrome |= view.layer == FrameLayer::Chrome;
        }
        self.cache.retain(frame_index);
        any_chrome
    }

    pub(super) fn ensure_targets(
        &mut self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
        use_glass: bool,
    ) {
        ensure_target(
            &mut self.scene,
            device,
            &self.texture_layout,
            &self.linear_sampler,
            "window scene target",
            width,
            height,
        );
        if use_glass {
            ensure_target(
                &mut self.chrome,
                device,
                &self.texture_layout,
                &self.linear_sampler,
                "window chrome target",
                width,
                height,
            );
            ensure_target(
                &mut self.composite,
                device,
                &self.texture_layout,
                &self.linear_sampler,
                "window composite target",
                width,
                height,
            );
        }
    }
}
