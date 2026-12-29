// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen RGBA render targets shared by scene, blur and glass passes.

use std::sync::atomic::{AtomicU64, Ordering};

use super::pipeline::TARGET_FORMAT;

static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);

/// A resizable offscreen color texture with a sampling bind group.
pub(crate) struct RenderTarget {
    pub(crate) texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    pub(crate) bind_group: wgpu::BindGroup,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) generation: u64,
}

impl RenderTarget {
    pub(crate) fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        label: &str,
        width: u32,
        height: u32,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("window target bind group"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        let generation = NEXT_GENERATION.fetch_add(1, Ordering::Relaxed);
        Self {
            texture,
            view,
            bind_group,
            width,
            height,
            generation,
        }
    }

    pub(crate) const fn matches(&self, width: u32, height: u32) -> bool {
        self.width == width && self.height == height
    }
}

/// Creates or resizes a target slot in place.
pub(crate) fn ensure_target(
    slot: &mut Option<RenderTarget>,
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    label: &str,
    width: u32,
    height: u32,
) {
    if slot
        .as_ref()
        .is_some_and(|target| target.matches(width, height))
    {
        return;
    }
    *slot = Some(RenderTarget::new(
        device, layout, sampler, label, width, height,
    ));
}
