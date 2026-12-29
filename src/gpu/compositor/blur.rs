// SPDX-License-Identifier: GPL-3.0-or-later

//! Separable blur chain used for internal glass over translucent chrome.

use crate::error::WindowError;

use super::pipeline::{TARGET_FORMAT, uniform_layout};
use super::target::{RenderTarget, ensure_target};

const GLOBALS_SIZE: u64 = 16;

/// Cheap blur configuration: one or two horizontal+vertical pass pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlurConfig {
    /// Number of separable pairs, clamped to `1..=2`.
    pub passes: u8,
}

impl BlurConfig {
    /// Clamps a raw pass count into the supported `1..=2` range.
    #[must_use]
    pub const fn from_passes(passes: u8) -> Self {
        Self {
            passes: if passes < 1 {
                1
            } else if passes > 2 {
                2
            } else {
                passes
            },
        }
    }
}

impl Default for BlurConfig {
    fn default() -> Self {
        Self { passes: 1 }
    }
}

pub(crate) struct BlurChain {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    pipeline: wgpu::RenderPipeline,
    dir_h: wgpu::BindGroup,
    dir_v: wgpu::BindGroup,
    a: Option<RenderTarget>,
    b: Option<RenderTarget>,
    passes: u8,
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

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("window blur shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/blur.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("window blur layout"),
            bind_group_layouts: &[Some(texture_layout), Some(&globals_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("window blur pipeline"),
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
                    format: TARGET_FORMAT,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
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

    /// Blurs `source` into the internal ping-pong targets and returns the
    /// final blurred target.
    pub(crate) fn apply<'a>(
        &'a mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        source: &RenderTarget,
    ) -> Result<&'a RenderTarget, WindowError> {
        let (width, height) = (source.width.max(1), source.height.max(1));
        ensure_target(
            &mut self.a,
            device,
            &self.layout,
            &self.sampler,
            "window blur target a",
            width,
            height,
        );
        ensure_target(
            &mut self.b,
            device,
            &self.layout,
            &self.sampler,
            "window blur target b",
            width,
            height,
        );
        let a = self
            .a
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("blur target missing".to_owned()))?;
        let b = self
            .b
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("blur target missing".to_owned()))?;

        run_pass(
            encoder,
            &self.pipeline,
            &a.view,
            &source.bind_group,
            &self.dir_h,
        );
        run_pass(encoder, &self.pipeline, &b.view, &a.bind_group, &self.dir_v);
        if self.passes >= 2 {
            run_pass(encoder, &self.pipeline, &a.view, &b.bind_group, &self.dir_h);
            run_pass(encoder, &self.pipeline, &b.view, &a.bind_group, &self.dir_v);
        }
        Ok(b)
    }
}

fn create_direction_buffer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    direction: [f32; 2],
) -> wgpu::Buffer {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: GLOBALS_SIZE,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut data = [0_u8; GLOBALS_SIZE as usize];
    data[0..4].copy_from_slice(&direction[0].to_le_bytes());
    data[4..8].copy_from_slice(&direction[1].to_le_bytes());
    queue.write_buffer(&buffer, 0, &data);
    buffer
}

fn create_direction_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("window blur direction bind group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}

fn run_pass(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::RenderPipeline,
    target: &wgpu::TextureView,
    source: &wgpu::BindGroup,
    direction: &wgpu::BindGroup,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("window blur pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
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
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, source, &[]);
    pass.set_bind_group(1, direction, &[]);
    pass.draw(0..6, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_config_clamps_passes_to_one_or_two() {
        assert_eq!(BlurConfig::from_passes(0).passes, 1);
        assert_eq!(BlurConfig::from_passes(1).passes, 1);
        assert_eq!(BlurConfig::from_passes(2).passes, 2);
        assert_eq!(BlurConfig::from_passes(9).passes, 2);
    }
}
