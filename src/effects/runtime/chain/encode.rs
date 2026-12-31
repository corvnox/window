// SPDX-License-Identifier: GPL-3.0-or-later

//! Single shader pass encoding.

use crate::effects::runtime::frame::{FX_DATA_SLOT_STRIDE, pack_fx_data};

use super::compiled::CompiledShader;
use super::pass::PassResources;
use super::source::Source;

pub(super) struct PassInput<'a, 'b> {
    pub(super) encoder: &'b mut wgpu::CommandEncoder,
    pub(super) scene: &'a wgpu::TextureView,
    pub(super) progress: f32,
    pub(super) elapsed_seconds: f32,
    pub(super) slot: u32,
}

impl PassResources<'_> {
    pub(super) fn encode_shader(
        &self,
        input: &mut PassInput<'_, '_>,
        shader: &CompiledShader,
        target: usize,
        source: Source,
    ) {
        let offset = u64::from(input.slot) * FX_DATA_SLOT_STRIDE;
        let data = pack_fx_data(
            self.frame,
            input.progress,
            input.elapsed_seconds,
            self.viewport,
        );
        self.queue.write_buffer(self.uniform_buffer, offset, &data);
        let dynamic_offset = u32::try_from(offset).unwrap_or(0);
        let bind_group = self.create_bind_group(source, target, input.scene);
        let target_view = &self.offscreen.scratch[target].view;
        let mut pass = input
            .encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("corvnox effects pass"),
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
        pass.set_pipeline(&shader.pipeline);
        pass.set_bind_group(0, &bind_group, &[dynamic_offset]);
        pass.draw(0..3, 0..1);
        drop(pass);
    }
}
