// SPDX-License-Identifier: GPL-3.0-or-later

//! Scene render pass clearing the background and drawing content views.

use crate::error::WindowError;

use super::super::scene::FrameLayer;
use super::draw::draw_view;
use super::state::Compositor;

impl Compositor {
    pub(super) fn render_scene_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        clear: wgpu::Color,
        use_glass: bool,
        width: u32,
        height: u32,
    ) -> Result<(), WindowError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("scene target missing".to_owned()))?;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("window scene pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &scene.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.view_pipeline);
        for draw in &self.draws {
            if draw.layer == FrameLayer::Content {
                draw_view(&mut pass, &self.cache, draw, width, height);
            }
        }
        if !use_glass {
            for draw in &self.draws {
                if draw.layer == FrameLayer::Chrome {
                    draw_view(&mut pass, &self.cache, draw, width, height);
                }
            }
        }
        Ok(())
    }
}
