// SPDX-License-Identifier: GPL-3.0-or-later

//! Scratch texture copying and clearing.

use super::offscreen::OffscreenSet;

pub(super) fn copy_scratch(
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

pub(super) fn clear_offscreens(encoder: &mut wgpu::CommandEncoder, offscreen: &OffscreenSet) {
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
