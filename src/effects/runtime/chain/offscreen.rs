// SPDX-License-Identifier: GPL-3.0-or-later

//! Offscreen scratch textures and dummy binding target.

pub(super) struct OffscreenTexture {
    pub(super) texture: wgpu::Texture,
    pub(super) view: wgpu::TextureView,
}

pub(super) struct OffscreenSet {
    pub(super) scratch: [OffscreenTexture; 3],
    pub(super) dummy: OffscreenTexture,
}

impl OffscreenSet {
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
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
