// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame-view validation and per-id GPU texture cache.

use std::collections::HashMap;

use corvnox_types::Rgb8;

use crate::error::WindowError;

use super::TEXTURE_FORMAT;
use super::frame::{FrameView, ViewId};

struct CachedView {
    texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
    width: u32,
    height: u32,
    last_used: u64,
}

/// Reusable cache of uploaded view textures keyed by [`ViewId`].
pub(crate) struct ViewCache {
    entries: HashMap<ViewId, CachedView>,
    staging: Vec<u8>,
}

impl ViewCache {
    pub(crate) fn new() -> Self {
        Self {
            entries: HashMap::new(),
            staging: Vec::new(),
        }
    }

    /// Uploads one visible view when it is new, resized or marked dirty.
    pub(crate) fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        view: &FrameView<'_>,
        frame_index: u64,
    ) {
        let needs_recreate = self
            .entries
            .get(&view.id)
            .is_none_or(|cached| cached.width != view.width || cached.height != view.height);
        if needs_recreate {
            let (texture, bind_group) =
                create_texture(device, layout, sampler, view.width, view.height);
            self.entries.insert(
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
            if let Some(cached) = self.entries.get_mut(&view.id) {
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
        let Some(cached) = self.entries.get_mut(&view.id) else {
            return;
        };
        cached.last_used = frame_index;
        queue.write_texture(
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

    pub(crate) fn bind_group(&self, id: ViewId) -> Option<&wgpu::BindGroup> {
        self.entries.get(&id).map(|cached| &cached.bind_group)
    }

    /// Drops cached textures for views that were absent from this frame.
    pub(crate) fn retain(&mut self, frame_index: u64) {
        self.entries
            .retain(|_, cached| cached.last_used == frame_index);
    }
}

/// Whether a frame view has non-zero source and destination dimensions.
#[must_use]
pub fn is_visible(view: &FrameView<'_>) -> bool {
    view.width > 0 && view.height > 0 && view.w > 0 && view.h > 0
}

/// Validates that a visible view's pixel slice matches its dimensions.
pub fn validate_view(view: &FrameView<'_>) -> Result<(), WindowError> {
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
        label: Some("window view texture"),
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
        label: Some("window view bind group"),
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
    use crate::gpu::FrameLayer;

    fn frame<'a>(id: u64, pixels: &'a [Rgb8], dirty: bool) -> FrameView<'a> {
        FrameView {
            id: ViewId::new(id),
            pixels,
            rgba: None,
            layer: FrameLayer::Content,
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
            layer: FrameLayer::Chrome,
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
        let bad_rgba = FrameView {
            rgba: Some(&[0_u8; 12]),
            ..good
        };
        assert!(validate_view(&bad_rgba).is_err());
        let good_rgba = FrameView {
            rgba: Some(&[0_u8; 16]),
            ..good
        };
        assert!(validate_view(&good_rgba).is_ok());
        assert!(is_visible(&frame(4, &pixels, true)));
    }
}
