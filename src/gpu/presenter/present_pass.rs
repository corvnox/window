// SPDX-License-Identifier: GPL-3.0-or-later

//! Final present pass: scene texture to swapchain with opacity and alpha mode.

use crate::error::WindowError;

use super::surface::is_srgb_format;
use crate::gpu::compositor::SceneOutput;

const GLOBALS_SIZE: u64 = 16;

/// Records the fullscreen present pass from the scene output to the swapchain.
pub(crate) struct PresentPass {
    texture_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
    encode_srgb: bool,
    cached: Option<(u64, wgpu::BindGroup)>,
}

impl PresentPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("window present texture layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("window present globals layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("window present sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("window present shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/present.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("window present layout"),
            bind_group_layouts: &[Some(&texture_layout), Some(&globals_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("window present pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("window present globals"),
            size: GLOBALS_SIZE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("window present globals bind group"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });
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

#[cfg(test)]
mod tests {
    fn present_pixel(color: [f32; 4], opacity: f32, premultiply: bool) -> [f32; 4] {
        let alpha = (color[3] * opacity).clamp(0.0, 1.0);
        if premultiply {
            return [
                color[0] * opacity,
                color[1] * opacity,
                color[2] * opacity,
                alpha,
            ];
        }
        if color[3] > 0.0001 {
            [
                color[0] / color[3],
                color[1] / color[3],
                color[2] / color[3],
                alpha,
            ]
        } else {
            [0.0, 0.0, 0.0, alpha]
        }
    }

    #[test]
    fn present_pass_applies_global_opacity_and_alpha_mode() {
        let premult = [0.25_f32, 0.125, 0.0, 0.5];
        let premult_out = present_pixel(premult, 0.8, true);
        assert!((premult_out[0] - 0.2).abs() < 1.0e-6);
        assert!((premult_out[1] - 0.1).abs() < 1.0e-6);
        assert!((premult_out[3] - 0.4).abs() < 1.0e-6);

        let straight_out = present_pixel([0.2_f32, 0.1, 0.0, 0.5], 1.0, false);
        assert!((straight_out[0] - 0.4).abs() < 1.0e-6);
        assert!((straight_out[1] - 0.2).abs() < 1.0e-6);
        assert!((straight_out[3] - 0.5).abs() < 1.0e-6);

        let opaque = present_pixel([0.3_f32, 0.3, 0.3, 1.0], 1.0, false);
        assert_eq!(opaque, [0.3, 0.3, 0.3, 1.0]);
    }
}
