// SPDX-License-Identifier: GPL-3.0-or-later

//! Chain construction with an explicit animation step.

use crate::effects::loader::LoadedEffects;
use crate::effects::runtime::compile::{create_bind_group_layout, create_pipeline_layout};
use crate::effects::runtime::frame::FX_DATA_SLOT_STRIDE;

use super::compile_effects::compile_loaded_effects;
use super::effect_chain::EffectChain;
use super::offscreen::OffscreenSet;
use super::offscreen_ops::clear_offscreens;

impl EffectChain {
    /// Builds a chain with an explicit default animation step in milliseconds
    /// (usually `EffectsConfig::animation_step_ms`).
    #[must_use]
    pub fn new_with_step(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        effects: &LoadedEffects,
        default_step_ms: u32,
    ) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("corvnox effects sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let bind_group_layout = create_bind_group_layout(device);
        let pipeline_layout = create_pipeline_layout(device, &bind_group_layout);
        let offscreen = OffscreenSet::new(device, format, width, height);
        let compiled =
            compile_loaded_effects(device, &pipeline_layout, format, effects, default_step_ms);
        let uniform_slots = u32::try_from(compiled.max_passes.max(1))
            .unwrap_or(u32::MAX)
            .max(1);
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("corvnox effects uniform buffer"),
            size: u64::from(uniform_slots) * FX_DATA_SLOT_STRIDE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("corvnox effects init"),
        });
        clear_offscreens(&mut encoder, &offscreen);
        queue.submit(Some(encoder.finish()));

        Self {
            device: device.clone(),
            queue: queue.clone(),
            format,
            width,
            height,
            sampler,
            bind_group_layout,
            offscreen,
            uniform_buffer,
            uniform_slots,
            pipelines: compiled.pipelines,
            warnings: compiled.warnings,
            default_step_ms,
        }
    }
}
