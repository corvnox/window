// SPDX-License-Identifier: GPL-3.0-or-later

//! Compositor resource state and construction.

use super::super::scene::cache::ViewCache;
use super::blur::{BlurChain, BlurConfig};
use super::draw::DrawCommand;
use super::pipeline::{create_glass_pipeline, create_view_pipeline, texture_layout};
use super::sampler::create_sampler;
use super::target::RenderTarget;

/// Owns offscreen targets, view cache, blur chain and fullscreen pipelines.
pub struct Compositor {
    pub(super) texture_layout: wgpu::BindGroupLayout,
    pub(super) nearest_sampler: wgpu::Sampler,
    pub(super) linear_sampler: wgpu::Sampler,
    pub(super) view_pipeline: wgpu::RenderPipeline,
    pub(super) glass_pipeline: wgpu::RenderPipeline,
    pub(super) blur: BlurChain,
    pub(super) cache: ViewCache,
    pub(super) scene: Option<RenderTarget>,
    pub(super) chrome: Option<RenderTarget>,
    pub(super) composite: Option<RenderTarget>,
    pub(super) draws: Vec<DrawCommand>,
    pub(super) frame_index: u64,
}

impl Compositor {
    /// Creates pipelines, samplers and caches on `device`.
    #[must_use]
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let layout = texture_layout(device);
        let nearest_sampler =
            create_sampler(device, "window view sampler", wgpu::FilterMode::Nearest);
        let linear_sampler =
            create_sampler(device, "window blur sampler", wgpu::FilterMode::Linear);
        let view_pipeline = create_view_pipeline(device, &layout);
        let glass_pipeline = create_glass_pipeline(device, &layout);
        let blur = BlurChain::new(
            device,
            queue,
            &layout,
            &linear_sampler,
            BlurConfig::default(),
        );
        Self {
            texture_layout: layout,
            nearest_sampler,
            linear_sampler,
            view_pipeline,
            glass_pipeline,
            blur,
            cache: ViewCache::new(),
            scene: None,
            chrome: None,
            composite: None,
            draws: Vec::new(),
            frame_index: 0,
        }
    }

    /// Sets the number of separable blur pass pairs (`1..=2`).
    pub fn set_blur_passes(&mut self, passes: u8) {
        self.blur.set_passes(passes);
    }

    /// Current blur pass count (`1` or `2`).
    #[must_use]
    pub const fn blur_passes(&self) -> u8 {
        self.blur.passes()
    }
}
