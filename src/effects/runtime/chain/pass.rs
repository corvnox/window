// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-pass GPU resource bundle.

use std::num::NonZeroU64;

use crate::effects::runtime::frame::EffectFrame;

use super::offscreen::OffscreenSet;

pub(super) struct PassResources<'a> {
    pub(super) device: &'a wgpu::Device,
    pub(super) queue: &'a wgpu::Queue,
    pub(super) layout: &'a wgpu::BindGroupLayout,
    pub(super) sampler: &'a wgpu::Sampler,
    pub(super) uniform_buffer: &'a wgpu::Buffer,
    pub(super) offscreen: &'a OffscreenSet,
    pub(super) min_binding_size: Option<NonZeroU64>,
    pub(super) viewport: [f32; 2],
    pub(super) frame: &'a EffectFrame,
}
