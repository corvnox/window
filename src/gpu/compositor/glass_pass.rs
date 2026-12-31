// SPDX-License-Identifier: GPL-3.0-or-later

//! Glass composite pass mixing sharp, blurred and chrome textures.

use crate::error::WindowError;

use super::state::Compositor;

impl Compositor {
    pub(super) fn compose_glass(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        width: u32,
        height: u32,
    ) -> Result<(), WindowError> {
        self.render_chrome_pass(encoder, width, height)?;
        let blurred = {
            let scene = self
                .scene
                .as_ref()
                .ok_or_else(|| WindowError::Graphics("scene target missing".to_owned()))?;
            self.blur.apply(device, encoder, scene)?
        };
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("scene target missing".to_owned()))?;
        let chrome = self
            .chrome
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("chrome target missing".to_owned()))?;
        let composite = self
            .composite
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("composite target missing".to_owned()))?;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("window glass pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &composite.view,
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
        pass.set_pipeline(&self.glass_pipeline);
        pass.set_bind_group(0, &scene.bind_group, &[]);
        pass.set_bind_group(1, &blurred.bind_group, &[]);
        pass.set_bind_group(2, &chrome.bind_group, &[]);
        pass.draw(0..6, 0..1);
        Ok(())
    }
}
