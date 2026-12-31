// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome accumulation pass for internal glass.

use crate::error::WindowError;

use super::super::scene::FrameLayer;
use super::draw::draw_view;
use super::state::Compositor;

impl Compositor {
    pub(super) fn render_chrome_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        width: u32,
        height: u32,
    ) -> Result<(), WindowError> {
        let chrome = self
            .chrome
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("chrome target missing".to_owned()))?;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("window chrome pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &chrome.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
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
            if draw.layer == FrameLayer::Chrome {
                draw_view(&mut pass, &self.cache, draw, width, height);
            }
        }
        Ok(())
    }
}
