// SPDX-License-Identifier: GPL-3.0-or-later

//! Blur chain resources and pass-count state.

use super::super::pipeline::uniform_layout;
use super::super::target::RenderTarget;
use super::config::BlurConfig;
use super::direction::{create_direction_bind_group, create_direction_buffer};
use super::pipeline::create_blur_pipeline;

pub(crate) struct BlurChain {
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) sampler: wgpu::Sampler,
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) dir_h: wgpu::BindGroup,
    pub(super) dir_v: wgpu::BindGroup,
    pub(super) a: Option<RenderTarget>,
    pub(super) b: Option<RenderTarget>,
    pub(super) passes: u8,
}

impl BlurChain {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        config: BlurConfig,
    ) -> Self {
        let globals_layout = uniform_layout(device, "window blur globals layout");
        let dir_h_buffer =
            create_direction_buffer(device, queue, "window blur horizontal", [1.0, 0.0]);
        let dir_v_buffer =
            create_direction_buffer(device, queue, "window blur vertical", [0.0, 1.0]);
        let dir_h = create_direction_bind_group(device, &globals_layout, &dir_h_buffer);
        let dir_v = create_direction_bind_group(device, &globals_layout, &dir_v_buffer);
        let pipeline = create_blur_pipeline(device, texture_layout, &globals_layout);
        Self {
            layout: texture_layout.clone(),
            sampler: sampler.clone(),
            pipeline,
            dir_h,
            dir_v,
            a: None,
            b: None,
            passes: config.passes,
        }
    }

    pub(crate) const fn passes(&self) -> u8 {
        self.passes
    }

    pub(crate) fn set_passes(&mut self, passes: u8) {
        self.passes = BlurConfig::from_passes(passes).passes;
    }
}
