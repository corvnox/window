// SPDX-License-Identifier: GPL-3.0-or-later

//! Bind group construction for one effect pass.

use super::constants::{SCRATCH_A, SCRATCH_B, SCRATCH_PERSIST};
use super::pass::PassResources;
use super::source::Source;

impl PassResources<'_> {
    pub(super) fn create_bind_group(
        &self,
        source: Source,
        target: usize,
        scene: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        let source_view = match source {
            Source::Input => scene,
            Source::Chain(index) => &self.offscreen.scratch[index].view,
        };
        let dummy_view = &self.offscreen.dummy.view;
        let a_view = if target == SCRATCH_A {
            dummy_view
        } else {
            &self.offscreen.scratch[SCRATCH_A].view
        };
        let b_view = if target == SCRATCH_B {
            dummy_view
        } else {
            &self.offscreen.scratch[SCRATCH_B].view
        };
        let persist_view = if target == SCRATCH_PERSIST {
            dummy_view
        } else {
            &self.offscreen.scratch[SCRATCH_PERSIST].view
        };
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("corvnox effects bind group"),
            layout: self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: self.uniform_buffer,
                        offset: 0,
                        size: self.min_binding_size,
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(source_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(a_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(b_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(persist_view),
                },
            ],
        })
    }
}
