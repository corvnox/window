// SPDX-License-Identifier: GPL-3.0-or-later

//! Blur-direction uniform buffers and bind groups.

pub(super) const GLOBALS_SIZE: u64 = 16;

pub(super) fn create_direction_buffer(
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

pub(super) fn create_direction_bind_group(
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
