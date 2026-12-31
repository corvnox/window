// SPDX-License-Identifier: GPL-3.0-or-later

//! Present pass resources and uniform updates.

use super::super::surface::is_srgb_format;
use super::globals::{GLOBALS_SIZE, create_globals_bind_group, create_globals_buffer};
use super::layout::{create_globals_layout, create_texture_layout};
use super::pipeline::{create_pipeline, create_sampler};

/// Records the fullscreen present pass from the scene output to the swapchain.
pub(crate) struct PresentPass {
    pub(super) texture_layout: wgpu::BindGroupLayout,
    pub(super) sampler: wgpu::Sampler,
    pub(super) pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    pub(super) globals_bind_group: wgpu::BindGroup,
    encode_srgb: bool,
    pub(super) cached: Option<(u64, wgpu::BindGroup)>,
}

impl PresentPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        let texture_layout = create_texture_layout(device);
        let globals_layout = create_globals_layout(device);
        let sampler = create_sampler(device);
        let pipeline = create_pipeline(device, &texture_layout, &globals_layout, format);
        let globals_buffer = create_globals_buffer(device);
        let globals_bind_group =
            create_globals_bind_group(device, &globals_layout, &globals_buffer);
        let pass = Self {
            texture_layout,
            sampler,
            pipeline,
            globals_buffer,
            globals_bind_group,
            encode_srgb: !is_srgb_format(format),
            cached: None,
        };
        pass.write_globals(queue, 1.0, false);
        pass
    }

    fn write_globals(&self, queue: &wgpu::Queue, opacity: f32, premultiply: bool) {
        let mut data = [0_u8; GLOBALS_SIZE as usize];
        let premultiply = if premultiply { 1.0_f32 } else { 0.0_f32 };
        let encode_srgb = if self.encode_srgb { 1.0_f32 } else { 0.0_f32 };
        data[0..4].copy_from_slice(&opacity.to_le_bytes());
        data[4..8].copy_from_slice(&premultiply.to_le_bytes());
        data[8..12].copy_from_slice(&encode_srgb.to_le_bytes());
        queue.write_buffer(&self.globals_buffer, 0, &data);
    }

    /// Updates the final opacity and surface alpha-mode flags.
    pub(crate) fn set_globals(&self, queue: &wgpu::Queue, opacity: f32, premultiply: bool) {
        self.write_globals(queue, opacity, premultiply);
    }
}
