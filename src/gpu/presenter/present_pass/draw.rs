// SPDX-License-Identifier: GPL-3.0-or-later

//! Present pass recording for scene and effect-chain views.

use crate::error::WindowError;
use crate::gpu::compositor::SceneOutput;

use super::state::PresentPass;

impl PresentPass {
    /// Records the present pass drawing `output` into `target_view`.
    pub(crate) fn present(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        output: &SceneOutput<'_>,
        target_view: &wgpu::TextureView,
    ) -> Result<(), WindowError> {
        self.present_view(device, encoder, output.view, output.generation, target_view)
    }

    /// Records the present pass for an arbitrary scene/effect view.
    ///
    /// `cache_key` must stay stable while `view` is unchanged and change when
    /// the backing texture view changes (for example between effect chain
    /// ping-pong targets).
    pub(crate) fn present_view(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        cache_key: u64,
        target_view: &wgpu::TextureView,
    ) -> Result<(), WindowError> {
        let needs_bind_group = self
            .cached
            .as_ref()
            .is_none_or(|(generation, _)| *generation != cache_key);
        if needs_bind_group {
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("window present scene bind group"),
                layout: &self.texture_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
            self.cached = Some((cache_key, bind_group));
        }
        let Some((_, bind_group)) = self.cached.as_ref() else {
            return Err(WindowError::Graphics(
                "present bind group missing".to_owned(),
            ));
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("window present pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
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
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, bind_group, &[]);
        pass.set_bind_group(1, &self.globals_bind_group, &[]);
        pass.draw(0..6, 0..1);
        Ok(())
    }
}
