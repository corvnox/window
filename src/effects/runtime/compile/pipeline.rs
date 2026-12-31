// SPDX-License-Identifier: GPL-3.0-or-later

//! Guarded WGSL pipeline compilation.

use std::borrow::Cow;

use super::info::compilation_error_messages;

/// Compiles one composed WGSL shader into a fullscreen render pipeline.
///
/// Validation errors are captured with `push_error_scope`/`pop_error_scope`
/// (polled synchronously with `pollster`) and returned as a readable message;
/// invalid shaders never abort the host or panic.
pub fn compile_pipeline(
    device: &wgpu::Device,
    pipeline_layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    label: &str,
    wgsl: &str,
) -> Result<wgpu::RenderPipeline, String> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(wgsl)),
    });
    let compilation = pollster::block_on(module.get_compilation_info());
    let compile_errors = compilation_error_messages(&compilation);
    if !compile_errors.is_empty() {
        let _ = pollster::block_on(scope.pop());
        return Err(format!("WGSL error: {}", compile_errors.join("; ")));
    }
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("fx_vs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fx_fs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let error = pollster::block_on(scope.pop());
    if let Some(error) = error {
        return Err(format!("wgpu validation: {error}"));
    }
    Ok(pipeline)
}
