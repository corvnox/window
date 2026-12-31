// SPDX-License-Identifier: GPL-3.0-or-later

//! Dirty-view upload into the per-id texture cache.

use super::super::frame::FrameView;
use super::encode::encode_rgba;
use super::texture::create_texture;
use super::view_cache::{CachedView, ViewCache};

impl ViewCache {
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
}
