// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen scene compositor: panes, optional chrome and internal glass.
//!
//! Rendering happens in three isolated stages:
//!
//! 1. Scene pass clears the offscreen `Rgba8UnormSrgb` target with the theme
//!    background premultiplied by the background opacity and draws straight-
//!    alpha [`FrameView`] layers with `One / OneMinusSrcAlpha` blending.
//! 2. Chrome pass (only when glass is active) accumulates translucent chrome
//!    into its own premultiplied target.
//! 3. Glass pass blurs the sharp scene, mixes sharp and blurred backdrops by
//!    chrome coverage, and composites chrome over the result.
//!
//! [`Compositor::render_scene`] returns [`SceneOutput`], a stable texture view
//! of the final scene/chrome composition. Effect chains can consume that view
//! before handing the result to the presenter pass.

mod blur;
mod pipeline;
mod target;

use corvnox_types::Rgb8;

use crate::error::WindowError;

use super::scene::cache::ViewCache;
use super::scene::{FrameLayer, FrameView, TEXTURE_FORMAT, ViewId, is_visible};
use blur::{BlurChain, BlurConfig};
use pipeline::{create_glass_pipeline, create_view_pipeline, texture_layout};
use target::{RenderTarget, ensure_target};

/// Inputs for one offscreen scene composition pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneParams {
    /// Offscreen target width in pixels.
    pub width: u32,
    /// Offscreen target height in pixels.
    pub height: u32,
    /// Theme background color in sRGB.
    pub background: Rgb8,
    /// Background layer opacity (`ui.window.opacity` after fallbacks).
    pub background_alpha: f32,
    /// Whether internal glass blur runs under translucent chrome.
    pub glass: bool,
}

/// Final scene/chrome texture view, the insertion point for effects chains.
#[derive(Clone, Copy)]
pub struct SceneOutput<'a> {
    /// Premultiplied RGBA scene texture view (`Rgba8UnormSrgb`).
    pub view: &'a wgpu::TextureView,
    /// Backing texture of `view` (useful for copies/screenshots).
    pub texture: &'a wgpu::Texture,
    /// Monotonic generation of the backing target; changes on resize.
    pub generation: u64,
    /// Texture width in pixels.
    pub width: u32,
    /// Texture height in pixels.
    pub height: u32,
    /// Texture format (`Rgba8UnormSrgb`).
    pub format: wgpu::TextureFormat,
    /// Whether the glass blur composition ran this frame.
    pub glass_applied: bool,
    /// Whether any chrome layer was present this frame.
    pub chrome_present: bool,
}

struct DrawCommand {
    id: ViewId,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    layer: FrameLayer,
}

/// Owns offscreen targets, view cache, blur chain and fullscreen pipelines.
pub struct Compositor {
    texture_layout: wgpu::BindGroupLayout,
    nearest_sampler: wgpu::Sampler,
    linear_sampler: wgpu::Sampler,
    view_pipeline: wgpu::RenderPipeline,
    glass_pipeline: wgpu::RenderPipeline,
    blur: BlurChain,
    cache: ViewCache,
    scene: Option<RenderTarget>,
    chrome: Option<RenderTarget>,
    composite: Option<RenderTarget>,
    draws: Vec<DrawCommand>,
    frame_index: u64,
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

    /// Renders all visible views into the offscreen scene and returns the
    /// final scene/chrome composition view.
    ///
    /// The command encoder is left open for the caller to record effect passes
    /// and the final present pass before submitting.
    pub fn render_scene<'a>(
        &'a mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        views: &[FrameView<'_>],
        params: &SceneParams,
    ) -> Result<SceneOutput<'a>, WindowError> {
        let width = params.width.max(1);
        let height = params.height.max(1);
        self.frame_index = self.frame_index.wrapping_add(1);
        let frame_index = self.frame_index;
        self.draws.clear();
        let mut any_chrome = false;
        for view in views {
            if !is_visible(view) {
                continue;
            }
            self.cache.upload(
                device,
                queue,
                &self.texture_layout,
                &self.nearest_sampler,
                view,
                frame_index,
            );
            self.draws.push(DrawCommand {
                id: view.id,
                x: view.x,
                y: view.y,
                w: view.w,
                h: view.h,
                layer: view.layer,
            });
            any_chrome |= view.layer == FrameLayer::Chrome;
        }
        self.cache.retain(frame_index);

        let clear = premultiplied_background(params.background, params.background_alpha);
        let use_glass = params.glass && any_chrome;
        ensure_target(
            &mut self.scene,
            device,
            &self.texture_layout,
            &self.linear_sampler,
            "window scene target",
            width,
            height,
        );
        if use_glass {
            ensure_target(
                &mut self.chrome,
                device,
                &self.texture_layout,
                &self.linear_sampler,
                "window chrome target",
                width,
                height,
            );
            ensure_target(
                &mut self.composite,
                device,
                &self.texture_layout,
                &self.linear_sampler,
                "window composite target",
                width,
                height,
            );
        }

        self.render_scene_pass(encoder, clear, use_glass, width, height)?;

        if use_glass {
            self.render_chrome_pass(encoder, width, height)?;
            let blurred = {
                let scene = self
                    .scene
                    .as_ref()
                    .ok_or_else(|| WindowError::Graphics("scene target missing".to_owned()))?;
                self.blur.apply(device, encoder, scene)?
            };
            let scene = self
                .scene
                .as_ref()
                .ok_or_else(|| WindowError::Graphics("scene target missing".to_owned()))?;
            let chrome = self
                .chrome
                .as_ref()
                .ok_or_else(|| WindowError::Graphics("chrome target missing".to_owned()))?;
            let composite = self
                .composite
                .as_ref()
                .ok_or_else(|| WindowError::Graphics("composite target missing".to_owned()))?;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("window glass pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &composite.view,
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
            pass.set_pipeline(&self.glass_pipeline);
            pass.set_bind_group(0, &scene.bind_group, &[]);
            pass.set_bind_group(1, &blurred.bind_group, &[]);
            pass.set_bind_group(2, &chrome.bind_group, &[]);
            pass.draw(0..6, 0..1);
        }

        let target = if use_glass {
            self.composite.as_ref()
        } else {
            self.scene.as_ref()
        }
        .ok_or_else(|| WindowError::Graphics("scene output target missing".to_owned()))?;
        Ok(SceneOutput {
            view: &target.view,
            texture: &target.texture,
            generation: target.generation,
            width,
            height,
            format: TEXTURE_FORMAT,
            glass_applied: use_glass,
            chrome_present: any_chrome,
        })
    }

    fn render_scene_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        clear: wgpu::Color,
        use_glass: bool,
        width: u32,
        height: u32,
    ) -> Result<(), WindowError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("scene target missing".to_owned()))?;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("window scene pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &scene.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.view_pipeline);
        for draw in &self.draws {
            if draw.layer == FrameLayer::Content {
                draw_view(&mut pass, &self.cache, draw, width, height);
            }
        }
        if !use_glass {
            for draw in &self.draws {
                if draw.layer == FrameLayer::Chrome {
                    draw_view(&mut pass, &self.cache, draw, width, height);
                }
            }
        }
        Ok(())
    }

    fn render_chrome_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        width: u32,
        height: u32,
    ) -> Result<(), WindowError> {
        let chrome = self
            .chrome
            .as_ref()
            .ok_or_else(|| WindowError::Graphics("chrome target missing".to_owned()))?;
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("window chrome pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &chrome.view,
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
        pass.set_pipeline(&self.view_pipeline);
        for draw in &self.draws {
            if draw.layer == FrameLayer::Chrome {
                draw_view(&mut pass, &self.cache, draw, width, height);
            }
        }
        Ok(())
    }
}

fn create_sampler(device: &wgpu::Device, label: &str, filter: wgpu::FilterMode) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some(label),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: filter,
        min_filter: filter,
        ..Default::default()
    })
}

fn draw_view(
    pass: &mut wgpu::RenderPass<'_>,
    cache: &ViewCache,
    draw: &DrawCommand,
    target_width: u32,
    target_height: u32,
) {
    let Some(bind_group) = cache.bind_group(draw.id) else {
        return;
    };
    let Some(max_w) = target_width.checked_sub(draw.x).filter(|&value| value > 0) else {
        return;
    };
    let Some(max_h) = target_height.checked_sub(draw.y).filter(|&value| value > 0) else {
        return;
    };
    let w = draw.w.min(max_w);
    let h = draw.h.min(max_h);
    if w == 0 || h == 0 {
        return;
    }
    pass.set_viewport(draw.x as f32, draw.y as f32, w as f32, h as f32, 0.0, 1.0);
    pass.set_bind_group(0, bind_group, &[]);
    pass.draw(0..6, 0..1);
}

/// Converts an sRGB channel to linear light for offscreen clear values.
#[must_use]
pub(crate) fn srgb_to_linear_channel(value: u8) -> f32 {
    let c = f32::from(value) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Builds the premultiplied linear clear color for the scene target.
#[must_use]
pub(crate) fn premultiplied_background(color: Rgb8, alpha: f32) -> wgpu::Color {
    let a = if alpha.is_finite() {
        f64::from(alpha.clamp(0.0, 1.0))
    } else {
        1.0
    };
    wgpu::Color {
        r: f64::from(srgb_to_linear_channel(color.r)) * a,
        g: f64::from(srgb_to_linear_channel(color.g)) * a,
        b: f64::from(srgb_to_linear_channel(color.b)) * a,
        a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiplied_background_linearizes_and_scales_by_alpha() {
        let white = premultiplied_background(Rgb8::new(255, 255, 255), 0.5);
        assert!((white.r - 0.5).abs() < 1.0e-6);
        assert!((white.g - 0.5).abs() < 1.0e-6);
        assert!((white.b - 0.5).abs() < 1.0e-6);
        assert!((white.a - 0.5).abs() < 1.0e-6);

        let transparent = premultiplied_background(Rgb8::new(200, 100, 50), 0.0);
        assert_eq!(transparent.r, 0.0);
        assert_eq!(transparent.a, 0.0);

        let mid = premultiplied_background(Rgb8::new(128, 128, 128), 1.0);
        assert!((mid.r - f64::from(srgb_to_linear_channel(128))).abs() < 1.0e-6);
        assert!((mid.a - 1.0).abs() < 1.0e-6);

        let nan = premultiplied_background(Rgb8::new(255, 255, 255), f32::NAN);
        assert!((nan.a - 1.0).abs() < 1.0e-6);
    }

    fn read_rgba(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        width: u32,
        height: u32,
    ) -> Vec<[u8; 4]> {
        let unpadded = width * 4;
        let padded = unpadded.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("window compositor test readback"),
            size: u64::from(padded) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(encoder.finish()));
        let slice = buffer.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        receiver
            .recv()
            .expect("map callback")
            .expect("buffer mapping");
        let data = slice.get_mapped_range().expect("mapped range");
        let mut pixels = Vec::with_capacity((width * height) as usize);
        for row in 0..height as usize {
            let start = row * padded as usize;
            for col in 0..width as usize {
                let index = start + col * 4;
                pixels.push([
                    data[index],
                    data[index + 1],
                    data[index + 2],
                    data[index + 3],
                ]);
            }
        }
        drop(data);
        buffer.unmap();
        pixels
    }

    #[test]
    fn offscreen_compositing_matches_reference_pixels_when_adapter_available() {
        let instance = wgpu::Instance::default();
        let Ok(adapter) =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                force_fallback_adapter: false,
                compatible_surface: None,
                apply_limit_buckets: false,
            }))
        else {
            return;
        };
        let Ok((device, queue)) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        else {
            return;
        };
        let mut compositor = Compositor::new(&device, &queue);
        let content = [
            255_u8, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255,
        ];
        let views = [FrameView {
            id: ViewId::new(1),
            pixels: &[],
            rgba: Some(&content),
            layer: FrameLayer::Content,
            width: 2,
            height: 2,
            x: 0,
            y: 0,
            w: 2,
            h: 2,
            dirty: true,
        }];
        let params = SceneParams {
            width: 2,
            height: 2,
            background: Rgb8::new(255, 255, 255),
            background_alpha: 0.5,
            glass: false,
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let output = compositor
            .render_scene(&device, &queue, &mut encoder, &views, &params)
            .expect("scene render");
        queue.submit(Some(encoder.finish()));
        let pixels = read_rgba(&device, &queue, output.texture, 2, 2);
        assert_eq!(pixels[0], [255, 0, 0, 255], "opaque text stays opaque");
        assert_eq!(pixels[3], [255, 255, 255, 255], "opaque cell stays opaque");
        let background = pixels[1];
        assert!((background[0] as i16 - 188).abs() <= 2);
        assert!((background[1] as i16 - 188).abs() <= 2);
        assert!((background[2] as i16 - 188).abs() <= 2);
        assert!((background[3] as i16 - 128).abs() <= 1);

        // Clean-view upload skip must match the full redraw pixel-for-pixel.
        let clean_views = [FrameView {
            dirty: false,
            ..views[0]
        }];
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let clean_output = compositor
            .render_scene(&device, &queue, &mut encoder, &clean_views, &params)
            .expect("clean scene render");
        queue.submit(Some(encoder.finish()));
        let clean_pixels = read_rgba(&device, &queue, clean_output.texture, 2, 2);
        assert_eq!(clean_pixels, pixels);

        let chrome = [0_u8, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let views = [
            views[0],
            FrameView {
                id: ViewId::new(2),
                pixels: &[],
                rgba: Some(&chrome),
                layer: FrameLayer::Chrome,
                width: 2,
                height: 2,
                x: 0,
                y: 0,
                w: 2,
                h: 2,
                dirty: true,
            },
        ];
        let glass_params = SceneParams {
            glass: true,
            ..params
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let output = compositor
            .render_scene(&device, &queue, &mut encoder, &views, &glass_params)
            .expect("glass render");
        assert!(output.glass_applied);
        assert!(output.chrome_present);
        queue.submit(Some(encoder.finish()));
        let pixels = read_rgba(&device, &queue, output.texture, 2, 2);
        assert_eq!(pixels[0], [0, 0, 255, 255], "chrome composites over glass");
        let uncovered = pixels[1];
        assert!((uncovered[0] as i16 - 188).abs() <= 2);
        assert!((uncovered[3] as i16 - 128).abs() <= 1);
    }

    #[test]
    fn glass_mix_keeps_terminal_sharp_and_blurs_under_chrome() {
        // Mirrors glass.wgsl: backdrop = mix(sharp, blurred, chrome.a);
        // out = chrome + backdrop * (1 - chrome.a).
        let sharp = [0.8_f32, 0.2, 0.1, 1.0];
        let blurred = [0.5_f32, 0.5, 0.5, 0.5];
        let opaque_chrome = [0.1_f32, 0.1, 0.8, 1.0];
        let no_chrome = [0.0_f32, 0.0, 0.0, 0.0];

        let glass_pixel = |chrome: [f32; 4]| -> [f32; 4] {
            let coverage = chrome[3];
            let mut out = [0.0_f32; 4];
            for i in 0..4 {
                let backdrop = sharp[i] * (1.0 - coverage) + blurred[i] * coverage;
                out[i] = chrome[i] + backdrop * (1.0 - coverage);
            }
            out
        };

        let sharp_only = glass_pixel(no_chrome);
        assert_eq!(sharp_only, sharp);

        let under_chrome = glass_pixel(opaque_chrome);
        assert_eq!(under_chrome, opaque_chrome);

        let half_chrome = [0.2_f32, 0.0, 0.4, 0.5];
        let out = glass_pixel(half_chrome);
        for i in 0..4 {
            let backdrop = sharp[i] * 0.5 + blurred[i] * 0.5;
            assert!((out[i] - (half_chrome[i] + backdrop * 0.5)).abs() < 1.0e-6);
        }
    }
}
