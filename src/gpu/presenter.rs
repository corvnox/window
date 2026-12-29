// SPDX-License-Identifier: GPL-3.0-or-later

//! wgpu surface, blit pipeline and cached texture upload for terminal frames.

use std::collections::HashMap;
use std::sync::Arc;

use corvnox_types::Rgb8;
use winit::window::Window;

use crate::error::WindowError;

const TEXTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
/// Uniform buffer size for the shader globals (two `f32` values, padded).
const GLOBALS_SIZE: u64 = 16;

/// Stable identifier for a cached presentation view.
///
/// Callers reuse the same id for the same logical element (tab strip, pane,
/// label) across frames so its texture and bind group are kept in the GPU
/// cache; changing the id allocates a new cache entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ViewId(u64);

impl ViewId {
    /// Creates a view id from its raw value.
    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Returns the raw id value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// One pane or chrome frame positioned in window pixels.
pub struct FrameView<'a> {
    /// Stable id selecting this view's cached GPU resources.
    pub id: ViewId,
    /// RGB pixels for the surface (used unless `rgba` is `Some`).
    pub pixels: &'a [Rgb8],
    /// Optional straight-alpha RGBA8 pixels (`width * height * 4` bytes). When
    /// present the view is composited over earlier views with alpha blending.
    pub rgba: Option<&'a [u8]>,
    /// Source width in pixels.
    pub width: u32,
    /// Source height in pixels.
    pub height: u32,
    /// Destination x in window pixels.
    pub x: u32,
    /// Destination y in window pixels.
    pub y: u32,
    /// Destination width in window pixels.
    pub w: u32,
    /// Destination height in window pixels.
    pub h: u32,
    /// Whether the pixels changed since the previous frame. Clean views with a
    /// matching cached texture skip the RGBA conversion and GPU upload.
    pub dirty: bool,
}

struct CachedView {
    texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    width: u32,
    height: u32,
    last_used: u64,
}

struct DrawCommand {
    id: ViewId,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    overlay: bool,
}

/// Owns wgpu surface state and uploads soft-rendered RGB frames.
///
/// Textures and bind groups are cached per [`ViewId`] and only recreated when
/// a view's dimensions change or the view disappears for a frame. Uploads are
/// skipped for clean views whose cached texture still matches. A single
/// staging buffer is reused for RGBA conversion and the draw list is kept
/// allocated between frames.
///
/// Transparency: the surface alpha mode is chosen from
/// `PostMultiplied`/`PreMultiplied` when the backend advertises them; otherwise
/// the window stays opaque and [`Self::set_opacity`] records the request while
/// [`Self::effective_opacity`] remains `1.0`. The fragment pipeline replaces
/// RGB and preserves the clear alpha, so the whole frame is composited at the
/// requested opacity; with `PreMultiplied` surfaces RGB is premultiplied in the
/// shader.
pub struct GpuPresenter {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    overlay_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
    cache: HashMap<ViewId, CachedView>,
    draws: Vec<DrawCommand>,
    staging: Vec<u8>,
    frame_index: u64,
    transparent: bool,
    premultiply: bool,
    opacity: f32,
    effective_opacity: f32,
}

impl GpuPresenter {
    /// Creates a wgpu surface and blit pipeline for a winit window.
    pub fn new(
        window: Arc<Window>,
        instance: &wgpu::Instance,
        width: u32,
        height: u32,
    ) -> Result<Self, WindowError> {
        let surface = instance
            .create_surface(window)
            .map_err(|error| WindowError::Graphics(format!("create surface: {error}")))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
            apply_limit_buckets: false,
        }))
        .map_err(|error| WindowError::Graphics(format!("request adapter: {error}")))?;
        let capabilities = surface.get_capabilities(&adapter);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|error| WindowError::Graphics(format!("request device: {error}")))?;
        let mut config = surface
            .get_default_config(&adapter, width.max(1), height.max(1))
            .ok_or_else(|| {
                WindowError::Graphics("surface has no default configuration".to_owned())
            })?;
        let alpha_mode = preferred_alpha_mode(&capabilities.alpha_modes, config.alpha_mode);
        let transparent = matches!(
            alpha_mode,
            wgpu::CompositeAlphaMode::PreMultiplied | wgpu::CompositeAlphaMode::PostMultiplied
        );
        config.alpha_mode = alpha_mode;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("window terminal blit"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("terminal texture layout"),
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
            label: Some("window globals layout"),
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
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("terminal blit layout"),
            bind_group_layouts: &[Some(&bind_group_layout), Some(&globals_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("terminal blit pipeline"),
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
                    format: config.format,
                    // Replace RGB but preserve the clear alpha so the whole
                    // frame composites at the requested window opacity.
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent::REPLACE,
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let overlay_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("terminal overlay pipeline"),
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
                entry_point: Some("fs_overlay"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::Zero,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("terminal sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("window globals"),
            size: GLOBALS_SIZE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("window globals bind group"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });
        let premultiply = alpha_mode == wgpu::CompositeAlphaMode::PreMultiplied;
        let presenter = Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            overlay_pipeline,
            bind_group_layout,
            sampler,
            globals_buffer,
            globals_bind_group,
            cache: HashMap::new(),
            draws: Vec::new(),
            staging: Vec::new(),
            frame_index: 0,
            transparent,
            premultiply,
            opacity: 1.0,
            effective_opacity: 1.0,
        };
        presenter.write_globals();
        Ok(presenter)
    }

    /// Requests a window opacity in `0.2..=1.0`.
    ///
    /// When the surface has no transparent alpha mode the request is stored
    /// but the effective opacity stays `1.0` (safe opaque fallback). Changing
    /// the request after the window was created without transparency may still
    /// be invisible on compositors that require a creation-time hint; the
    /// renderer never fails in that case.
    pub fn set_opacity(&mut self, opacity: f32) {
        let requested = if opacity.is_finite() {
            opacity.clamp(0.2, 1.0)
        } else {
            1.0
        };
        self.opacity = requested;
        self.effective_opacity = if self.transparent { requested } else { 1.0 };
        self.write_globals();
    }

    /// Effective opacity applied to the presented surface (`1.0` if opaque).
    #[must_use]
    pub const fn effective_opacity(&self) -> f32 {
        self.effective_opacity
    }

    /// Last requested opacity before backend fallback.
    #[must_use]
    pub const fn requested_opacity(&self) -> f32 {
        self.opacity
    }

    /// Whether the surface can composite a non-opaque alpha channel.
    #[must_use]
    pub const fn supports_transparency(&self) -> bool {
        self.transparent
    }

    fn write_globals(&self) {
        let premultiply = if self.premultiply { 1.0_f32 } else { 0.0_f32 };
        let mut data = [0_u8; GLOBALS_SIZE as usize];
        data[0..4].copy_from_slice(&self.effective_opacity.to_le_bytes());
        data[4..8].copy_from_slice(&premultiply.to_le_bytes());
        self.queue.write_buffer(&self.globals_buffer, 0, &data);
    }

    /// Reconfigures the swapchain for a new window size.
    pub fn resize(&mut self, width: u32, height: u32) {
        let width = width.max(1);
        let height = height.max(1);
        if self.config.width == width && self.config.height == height {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    /// Uploads RGB frames for all visible views and presents them.
    pub fn present_views(&mut self, views: &[FrameView<'_>]) -> Result<(), WindowError> {
        for view in views {
            validate_view(view)?;
        }
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(WindowError::Graphics("surface validation error".to_owned()));
            }
        };
        let output_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.frame_index = self.frame_index.wrapping_add(1);
        let frame_index = self.frame_index;
        self.draws.clear();
        for view in views {
            if !is_visible(view) {
                continue;
            }
            self.upload_view(view, frame_index);
            self.draws.push(DrawCommand {
                id: view.id,
                x: view.x,
                y: view.y,
                w: view.w,
                h: view.h,
                overlay: view.rgba.is_some(),
            });
        }
        self.cache
            .retain(|_, cached| cached.last_used == frame_index);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("terminal frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("terminal pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &output_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: f64::from(self.effective_opacity),
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(1, &self.globals_bind_group, &[]);
            for command in &self.draws {
                let Some(cached) = self.cache.get(&command.id) else {
                    continue;
                };
                pass.set_viewport(
                    command.x as f32,
                    command.y as f32,
                    command.w as f32,
                    command.h as f32,
                    0.0,
                    1.0,
                );
                if command.overlay {
                    pass.set_pipeline(&self.overlay_pipeline);
                } else {
                    pass.set_pipeline(&self.pipeline);
                }
                pass.set_bind_group(0, &cached.bind_group, &[]);
                pass.draw(0..6, 0..1);
            }
        }
        self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
        Ok(())
    }

    /// Uploads one full-window RGB frame and presents it.
    pub fn present(&mut self, pixels: &[Rgb8], width: u32, height: u32) -> Result<(), WindowError> {
        let (window_w, window_h) = (self.config.width, self.config.height);
        let view = FrameView {
            id: ViewId::new(0),
            pixels,
            rgba: None,
            width,
            height,
            x: 0,
            y: 0,
            w: window_w,
            h: window_h,
            dirty: true,
        };
        self.present_views(&[view])
    }

    fn upload_view(&mut self, view: &FrameView<'_>, frame_index: u64) {
        let needs_recreate = self
            .cache
            .get(&view.id)
            .is_none_or(|cached| cached.width != view.width || cached.height != view.height);
        if needs_recreate {
            let (texture, bind_group) = create_texture(
                &self.device,
                &self.bind_group_layout,
                &self.sampler,
                view.width,
                view.height,
            );
            self.cache.insert(
                view.id,
                CachedView {
                    texture,
                    bind_group,
                    width: view.width,
                    height: view.height,
                    last_used: frame_index,
                },
            );
        } else if !view.dirty {
            if let Some(cached) = self.cache.get_mut(&view.id) {
                cached.last_used = frame_index;
            }
            return;
        }
        let bytes: &[u8] = match view.rgba {
            Some(rgba) => rgba,
            None => {
                encode_rgba(view.pixels, &mut self.staging);
                &self.staging
            }
        };
        let Some(cached) = self.cache.get_mut(&view.id) else {
            return;
        };
        cached.last_used = frame_index;
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &cached.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(view.width.saturating_mul(4)),
                rows_per_image: Some(view.height),
            },
            wgpu::Extent3d {
                width: view.width,
                height: view.height,
                depth_or_array_layers: 1,
            },
        );
    }
}

/// Chooses a non-opaque alpha mode when the surface supports one.
///
/// Post-multiplied is preferred because the shader can emit straight RGB; a
/// pre-multiplied surface premultiplies RGB in the shader instead. Without a
/// transparent-capable mode the default opaque mode is kept.
fn preferred_alpha_mode(
    supported: &[wgpu::CompositeAlphaMode],
    default: wgpu::CompositeAlphaMode,
) -> wgpu::CompositeAlphaMode {
    if supported.contains(&wgpu::CompositeAlphaMode::PostMultiplied) {
        wgpu::CompositeAlphaMode::PostMultiplied
    } else if supported.contains(&wgpu::CompositeAlphaMode::PreMultiplied) {
        wgpu::CompositeAlphaMode::PreMultiplied
    } else {
        default
    }
}

fn is_visible(view: &FrameView<'_>) -> bool {
    view.width > 0 && view.height > 0 && view.w > 0 && view.h > 0
}

fn validate_view(view: &FrameView<'_>) -> Result<(), WindowError> {
    if !is_visible(view) {
        return Ok(());
    }
    let expected = (view.width as usize)
        .checked_mul(view.height as usize)
        .ok_or_else(|| WindowError::Graphics("frame dimensions overflow".to_owned()))?;
    if let Some(rgba) = view.rgba {
        let expected_bytes = expected
            .checked_mul(4)
            .ok_or_else(|| WindowError::Graphics("frame dimensions overflow".to_owned()))?;
        if rgba.len() != expected_bytes {
            return Err(WindowError::Graphics(format!(
                "frame RGBA byte count {} does not match {}x{}",
                rgba.len(),
                view.width,
                view.height
            )));
        }
        return Ok(());
    }
    if view.pixels.len() != expected {
        return Err(WindowError::Graphics(format!(
            "frame pixel count {} does not match {}x{}",
            view.pixels.len(),
            view.width,
            view.height
        )));
    }
    Ok(())
}

fn encode_rgba(pixels: &[Rgb8], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(pixels.len().saturating_mul(4));
    for pixel in pixels {
        out.extend_from_slice(&[pixel.r, pixel.g, pixel.b, 0xff]);
    }
}

fn create_texture(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::BindGroup) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("terminal screen texture"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TEXTURE_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("terminal screen bind group"),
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
    (texture, bind_group)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame<'a>(id: u64, pixels: &'a [Rgb8], dirty: bool) -> FrameView<'a> {
        FrameView {
            id: ViewId::new(id),
            pixels,
            rgba: None,
            width: 2,
            height: 2,
            x: 0,
            y: 0,
            w: 10,
            h: 10,
            dirty,
        }
    }

    #[test]
    fn view_id_roundtrips_and_hashes_by_value() {
        let id = ViewId::new(42);
        assert_eq!(id.get(), 42);
        assert_eq!(id, ViewId::new(42));
        assert_ne!(id, ViewId::new(43));
    }

    #[test]
    fn encode_rgba_reuses_buffer_and_sets_opaque_alpha() {
        let mut out = Vec::new();
        encode_rgba(&[Rgb8::new(1, 2, 3), Rgb8::new(250, 251, 252)], &mut out);
        assert_eq!(out, [1, 2, 3, 0xff, 250, 251, 252, 0xff]);
        let capacity = out.capacity();
        encode_rgba(&[Rgb8::new(9, 8, 7)], &mut out);
        assert_eq!(out, [9, 8, 7, 0xff]);
        assert!(out.capacity() >= capacity);
    }

    #[test]
    fn validation_skips_hidden_views_and_rejects_mismatched_pixels() {
        let pixels = [Rgb8::new(0, 0, 0); 4];
        let hidden = FrameView {
            id: ViewId::new(1),
            pixels: &[],
            rgba: None,
            width: 0,
            height: 0,
            x: 0,
            y: 0,
            w: 10,
            h: 10,
            dirty: true,
        };
        assert!(!is_visible(&hidden));
        assert!(validate_view(&hidden).is_ok());
        let good = frame(2, &pixels, true);
        assert!(validate_view(&good).is_ok());
        let bad = FrameView {
            pixels: &pixels[..3],
            ..good
        };
        assert!(validate_view(&bad).is_err());
        assert!(is_visible(&frame(4, &pixels, true)));
    }

    #[test]
    fn alpha_mode_prefers_transparency_when_supported() {
        use wgpu::CompositeAlphaMode as Mode;
        let opaque = Mode::Opaque;
        assert_eq!(
            preferred_alpha_mode(
                &[Mode::Opaque, Mode::PostMultiplied, Mode::PreMultiplied],
                opaque
            ),
            Mode::PostMultiplied
        );
        assert_eq!(
            preferred_alpha_mode(&[Mode::Opaque, Mode::PreMultiplied], opaque),
            Mode::PreMultiplied
        );
        assert_eq!(preferred_alpha_mode(&[Mode::Opaque], opaque), Mode::Opaque);
        assert_eq!(preferred_alpha_mode(&[], Mode::Auto), Mode::Auto);
    }
}
