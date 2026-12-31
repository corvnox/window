// SPDX-License-Identifier: GPL-3.0-or-later

//! GPU post-processing chain state.

use super::compiled::CompiledPipeline;
use super::offscreen::OffscreenSet;

/// GPU post-processing chain for loaded effect pipelines.
pub struct EffectChain {
    pub(super) device: wgpu::Device,
    pub(super) queue: wgpu::Queue,
    pub(super) format: wgpu::TextureFormat,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) sampler: wgpu::Sampler,
    pub(super) bind_group_layout: wgpu::BindGroupLayout,
    pub(super) offscreen: OffscreenSet,
    pub(super) uniform_buffer: wgpu::Buffer,
    pub(super) uniform_slots: u32,
    pub(super) pipelines: Vec<CompiledPipeline>,
    pub(super) warnings: Vec<String>,
    pub(super) default_step_ms: u32,
}
