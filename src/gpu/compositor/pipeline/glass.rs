// SPDX-License-Identifier: GPL-3.0-or-later

//! Glass composite pipeline mixing sharp, blurred and chrome textures.

use super::layout::{TARGET_FORMAT, fullscreen_target};

/// Pipeline that composites sharp scene, blurred scene and accumulated chrome
/// into the final premultiplied scene/chrome target.
pub(crate) fn create_glass_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("window glass shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("../../shaders/glass.wgsl").into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("window glass layout"),
        bind_group_layouts: &[Some(layout), Some(layout), Some(layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("window glass pipeline"),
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
            targets: &[Some(fullscreen_target(TARGET_FORMAT))],
        }),
        multiview_mask: None,
        cache: None,
    })
}
