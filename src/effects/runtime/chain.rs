// SPDX-License-Identifier: GPL-3.0-or-later

//! GPU effect chain: offscreen ping-pong textures, guarded pipelines and
//! per-frame command encoding.
//!
//! The chain does not know about the swapchain, window opacity or UI
//! configuration. The compositor passes the scene texture view and a
//! [`EffectFrame`], encodes the active groups into its command encoder and
//! presents [`EffectOutput::view`].
//!
//! Texture roles:
//!
//! * `fx_backbuffer` is the current chain input: the external scene texture on
//!   the first pass, then the previous pass output.
//! * `fx_a` and `fx_b` are ping-pong scratch textures (default output).
//! * `fx_persist` keeps its contents between frames until a resize.
//! * When a pass writes to a texture, that texture is bound to a 1x1 dummy in
//!   the same pass; if the current input was the same texture it is copied to
//!   the other scratch texture first so reads remain valid.

use std::num::NonZeroU64;

use crate::effects::loader::LoadedEffects;
use crate::effects::pipeline::{Event, OutputTexture};
use crate::effects::runtime::compile::{
    compile_pipeline, create_bind_group_layout, create_pipeline_layout,
};
use crate::effects::runtime::frame::{
    EffectFrame, EffectOutput, FX_DATA_BYTES, FX_DATA_SLOT_STRIDE, pack_fx_data,
};
use crate::effects::scheduler::Scheduler;

const SCRATCH_A: usize = 0;
const SCRATCH_B: usize = 1;
const SCRATCH_PERSIST: usize = 2;
const DEFAULT_STEP_MS: u32 = 8;

struct OffscreenTexture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

struct OffscreenSet {
    scratch: [OffscreenTexture; 3],
    dummy: OffscreenTexture,
}

impl OffscreenSet {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat, width: u32, height: u32) -> Self {
        Self {
            scratch: [
                create_texture(device, format, width, height, "corvnox effects scratch a"),
                create_texture(device, format, width, height, "corvnox effects scratch b"),
                create_texture(device, format, width, height, "corvnox effects persist"),
            ],
            dummy: create_texture(device, format, 1, 1, "corvnox effects dummy"),
        }
    }
}

fn create_texture(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    label: &str,
) -> OffscreenTexture {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    OffscreenTexture { texture, view }
}

struct CompiledShader {
    pipeline: wgpu::RenderPipeline,
}

struct CompiledGroup {
    output_texture: OutputTexture,
    shaders: Vec<CompiledShader>,
}

struct CompiledPipeline {
    #[allow(dead_code)]
    name: String,
    groups: Vec<CompiledGroup>,
    scheduler: Scheduler,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Input,
    Chain(usize),
}

/// GPU post-processing chain for loaded effect pipelines.
pub struct EffectChain {
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    sampler: wgpu::Sampler,
    bind_group_layout: wgpu::BindGroupLayout,
    offscreen: OffscreenSet,
    uniform_buffer: wgpu::Buffer,
    uniform_slots: u32,
    pipelines: Vec<CompiledPipeline>,
    warnings: Vec<String>,
    default_step_ms: u32,
}

impl EffectChain {
    /// Builds a chain using the default 8 ms animation step.
    #[must_use]
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        effects: &LoadedEffects,
    ) -> Self {
        Self::new_with_step(
            device,
            queue,
            format,
            width,
            height,
            effects,
            DEFAULT_STEP_MS,
        )
    }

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

        let mut warnings = Vec::new();
        let mut pipelines = Vec::new();
        let mut max_passes = 0_usize;
        for loaded in &effects.pipelines {
            let scheduler = Scheduler::new(&loaded.pipeline, default_step_ms);
            let mut groups = Vec::with_capacity(loaded.pipeline.groups.len());
            let mut runnable_shaders = 0_usize;
            for (group_index, group) in loaded.pipeline.groups.iter().enumerate() {
                let mut shaders = Vec::new();
                if let Some(loaded_group) = loaded
                    .groups
                    .iter()
                    .find(|candidate| candidate.group_index == group_index)
                {
                    for loaded_shader in &loaded_group.shaders {
                        let label = format!(
                            "corvnox effects {}/group{group_index}/{}",
                            loaded.name, loaded_shader.name
                        );
                        match compile_pipeline(
                            device,
                            &pipeline_layout,
                            format,
                            &label,
                            &loaded_shader.wgsl,
                        ) {
                            Ok(pipeline) => shaders.push(CompiledShader { pipeline }),
                            Err(message) => warnings.push(format!(
                                "effects: shader '{}' in pipeline '{}' group {group_index} skipped: {message}",
                                loaded_shader.name, loaded.name
                            )),
                        }
                    }
                }
                runnable_shaders += shaders.len();
                groups.push(CompiledGroup {
                    output_texture: group.output_texture,
                    shaders,
                });
            }
            if runnable_shaders > 0 {
                max_passes = max_passes.saturating_add(runnable_shaders);
                pipelines.push(CompiledPipeline {
                    name: loaded.name.clone(),
                    groups,
                    scheduler,
                });
            } else if loaded
                .pipeline
                .groups
                .iter()
                .any(|group| !group.shaders.is_empty())
            {
                warnings.push(format!(
                    "effects: pipeline '{}' has no runnable shaders and was skipped",
                    loaded.name
                ));
            }
        }
        let uniform_slots = u32::try_from(max_passes.max(1)).unwrap_or(u32::MAX).max(1);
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
            pipelines,
            warnings,
            default_step_ms,
        }
    }

    /// Target texture format supplied at construction.
    #[must_use]
    pub const fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Current offscreen width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Current offscreen height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Default animation step used for pipelines without `animation_step`.
    #[must_use]
    pub const fn default_step_ms(&self) -> u32 {
        self.default_step_ms
    }

    /// Warnings generated while compiling shaders.
    #[must_use]
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Recreates the offscreen textures for a new size and clears them.
    pub fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        let offscreen = OffscreenSet::new(&self.device, self.format, width, height);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("corvnox effects resize"),
            });
        clear_offscreens(&mut encoder, &offscreen);
        self.queue.submit(Some(encoder.finish()));
        self.offscreen = offscreen;
    }

    /// Forwards an animation event to every loaded pipeline scheduler.
    pub fn handle_event(&mut self, now_ms: u64, event: &Event) {
        for pipeline in &mut self.pipelines {
            pipeline.scheduler.handle_event(now_ms, event);
        }
    }

    /// Advances all schedulers to `now_ms`; returns whether anything is active.
    pub fn tick(&mut self, now_ms: u64) -> bool {
        let mut active = false;
        for pipeline in &mut self.pipelines {
            active |= pipeline.scheduler.tick(now_ms);
        }
        active
    }

    /// Whether any group is currently active.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.pipelines
            .iter()
            .any(|pipeline| pipeline.scheduler.is_active())
    }

    /// Earliest deadline across all schedulers (frame step or auto-stop).
    #[must_use]
    pub fn next_deadline_ms(&self) -> Option<u64> {
        let mut next: Option<u64> = None;
        for pipeline in &self.pipelines {
            if let Some(deadline) = pipeline.scheduler.next_deadline_ms() {
                next = Some(match next {
                    Some(current) => current.min(deadline),
                    None => deadline,
                });
            }
        }
        next
    }

    /// Runs the active groups inside `encoder`.
    ///
    /// Returns the scene view untouched when no group is active, otherwise the
    /// internal texture view holding the processed frame. The caller owns the
    /// command encoder submission; presentation of the returned view is also
    /// the caller's responsibility.
    pub fn process<'a>(
        &'a mut self,
        encoder: &mut wgpu::CommandEncoder,
        scene: &'a wgpu::TextureView,
        frame: &EffectFrame,
    ) -> EffectOutput<'a> {
        self.tick(frame.now_ms);
        let mut plan: Vec<(usize, usize, f32, f32)> = Vec::new();
        for (pipeline_index, pipeline) in self.pipelines.iter().enumerate() {
            for active in pipeline.scheduler.active_group_states() {
                if let Some(group) = pipeline.groups.get(active.index)
                    && !group.shaders.is_empty()
                {
                    plan.push((
                        pipeline_index,
                        active.index,
                        active.progress,
                        active.elapsed_seconds,
                    ));
                }
            }
        }
        if plan.is_empty() {
            return EffectOutput::Input(scene);
        }

        let min_binding_size = NonZeroU64::new(FX_DATA_BYTES as u64);
        let viewport = [self.width as f32, self.height as f32];
        let mut source = Source::Input;
        let mut slot: u32 = 0;
        let mut rendered_any = false;

        'passes: for (pipeline_index, group_index, progress, elapsed_seconds) in plan {
            let Some(pipeline) = self.pipelines.get(pipeline_index) else {
                continue;
            };
            let Some(group) = pipeline.groups.get(group_index) else {
                continue;
            };
            for shader in &group.shaders {
                if slot >= self.uniform_slots {
                    break 'passes;
                }
                let target = choose_target(group.output_texture, source);
                if source == Source::Chain(target) {
                    let copy_target = if target == SCRATCH_A {
                        SCRATCH_B
                    } else {
                        SCRATCH_A
                    };
                    copy_scratch(
                        encoder,
                        &self.offscreen,
                        target,
                        copy_target,
                        self.width,
                        self.height,
                    );
                    source = Source::Chain(copy_target);
                }
                let source_view = match source {
                    Source::Input => scene,
                    Source::Chain(index) => &self.offscreen.scratch[index].view,
                };
                let target_view = &self.offscreen.scratch[target].view;
                let dummy_view = &self.offscreen.dummy.view;
                let a_view = if target == SCRATCH_A {
                    dummy_view
                } else {
                    &self.offscreen.scratch[SCRATCH_A].view
                };
                let b_view = if target == SCRATCH_B {
                    dummy_view
                } else {
                    &self.offscreen.scratch[SCRATCH_B].view
                };
                let persist_view = if target == SCRATCH_PERSIST {
                    dummy_view
                } else {
                    &self.offscreen.scratch[SCRATCH_PERSIST].view
                };
                let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("corvnox effects bind group"),
                    layout: &self.bind_group_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                buffer: &self.uniform_buffer,
                                offset: 0,
                                size: min_binding_size,
                            }),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::TextureView(source_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(a_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 4,
                            resource: wgpu::BindingResource::TextureView(b_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 5,
                            resource: wgpu::BindingResource::TextureView(persist_view),
                        },
                    ],
                });
                let offset = u64::from(slot) * FX_DATA_SLOT_STRIDE;
                let data = pack_fx_data(frame, progress, elapsed_seconds, viewport);
                self.queue.write_buffer(&self.uniform_buffer, offset, &data);
                let dynamic_offset = u32::try_from(offset).unwrap_or(0);

                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("corvnox effects pass"),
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
                pass.set_pipeline(&shader.pipeline);
                pass.set_bind_group(0, &bind_group, &[dynamic_offset]);
                pass.draw(0..3, 0..1);
                drop(pass);

                slot += 1;
                source = Source::Chain(target);
                rendered_any = true;
            }
        }

        match (rendered_any, source) {
            (true, Source::Chain(index)) => {
                EffectOutput::Chain(&self.offscreen.scratch[index].view)
            }
            _ => EffectOutput::Input(scene),
        }
    }
}

fn choose_target(output: OutputTexture, source: Source) -> usize {
    match output {
        OutputTexture::Default => match source {
            Source::Chain(SCRATCH_A) => SCRATCH_B,
            Source::Chain(SCRATCH_B) => SCRATCH_A,
            _ => SCRATCH_A,
        },
        OutputTexture::A => SCRATCH_A,
        OutputTexture::B => SCRATCH_B,
        OutputTexture::Persist => SCRATCH_PERSIST,
    }
}

fn copy_scratch(
    encoder: &mut wgpu::CommandEncoder,
    offscreen: &OffscreenSet,
    source: usize,
    destination: usize,
    width: u32,
    height: u32,
) {
    let source_texture = &offscreen.scratch[source].texture;
    let destination_texture = &offscreen.scratch[destination].texture;
    encoder.copy_texture_to_texture(
        wgpu::TexelCopyTextureInfo {
            texture: source_texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyTextureInfo {
            texture: destination_texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
}

fn clear_offscreens(encoder: &mut wgpu::CommandEncoder, offscreen: &OffscreenSet) {
    for texture in offscreen
        .scratch
        .iter()
        .chain(std::iter::once(&offscreen.dummy))
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("corvnox effects clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &texture.view,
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_output_ping_pongs_between_a_and_b() {
        assert_eq!(
            choose_target(OutputTexture::Default, Source::Input),
            SCRATCH_A
        );
        assert_eq!(
            choose_target(OutputTexture::Default, Source::Chain(SCRATCH_A)),
            SCRATCH_B
        );
        assert_eq!(
            choose_target(OutputTexture::Default, Source::Chain(SCRATCH_B)),
            SCRATCH_A
        );
        assert_eq!(
            choose_target(OutputTexture::Default, Source::Chain(SCRATCH_PERSIST)),
            SCRATCH_A
        );
    }

    #[test]
    fn fixed_output_textures_are_respected() {
        assert_eq!(
            choose_target(OutputTexture::A, Source::Chain(SCRATCH_B)),
            SCRATCH_A
        );
        assert_eq!(choose_target(OutputTexture::B, Source::Input), SCRATCH_B);
        assert_eq!(
            choose_target(OutputTexture::Persist, Source::Input),
            SCRATCH_PERSIST
        );
    }
}
