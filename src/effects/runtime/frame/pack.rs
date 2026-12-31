// SPDX-License-Identifier: GPL-3.0-or-later

//! Uniform buffer packing for the WGSL prelude layout.

use super::effect_frame::EffectFrame;

/// Size in bytes of `FxData` as declared by the WGSL prelude.
pub const FX_DATA_BYTES: usize = 128;

/// Dynamic uniform offset stride. Uniform offsets must be 256-byte aligned.
pub const FX_DATA_SLOT_STRIDE: u64 = 256;

/// Packs `FxData` for one shader pass using the WGSL prelude layout.
#[must_use]
pub fn pack_fx_data(
    frame: &EffectFrame,
    progress: f32,
    elapsed_seconds: f32,
    viewport_size_pixels: [f32; 2],
) -> [u8; FX_DATA_BYTES] {
    let mut bytes = [0_u8; FX_DATA_BYTES];
    put_f32(&mut bytes, 0, viewport_size_pixels[0]);
    put_f32(&mut bytes, 4, viewport_size_pixels[1]);
    put_f32(&mut bytes, 8, frame.timestamp);
    put_f32(&mut bytes, 12, clamp_progress(progress));
    put_f32(&mut bytes, 16, elapsed_seconds);
    put_f32(&mut bytes, 32, frame.cursor_color[0]);
    put_f32(&mut bytes, 36, frame.cursor_color[1]);
    put_f32(&mut bytes, 40, frame.cursor_color[2]);
    put_f32(&mut bytes, 44, frame.cursor_color[3]);
    put_f32(&mut bytes, 48, frame.cursor_trail_color[0]);
    put_f32(&mut bytes, 52, frame.cursor_trail_color[1]);
    put_f32(&mut bytes, 56, frame.cursor_trail_color[2]);
    put_f32(&mut bytes, 60, frame.cursor_trail_color[3]);
    put_f32(&mut bytes, 64, frame.mouse_pos[0]);
    put_f32(&mut bytes, 68, frame.mouse_pos[1]);
    put_f32(&mut bytes, 80, frame.cursor_trail_edge[0]);
    put_f32(&mut bytes, 84, frame.cursor_trail_edge[1]);
    put_f32(&mut bytes, 88, frame.cursor_trail_edge[2]);
    put_f32(&mut bytes, 92, frame.cursor_trail_edge[3]);
    put_f32(&mut bytes, 96, frame.cursor_trail_prev_edge[0]);
    put_f32(&mut bytes, 100, frame.cursor_trail_prev_edge[1]);
    put_f32(&mut bytes, 104, frame.cursor_trail_prev_edge[2]);
    put_f32(&mut bytes, 108, frame.cursor_trail_prev_edge[3]);
    put_f32(&mut bytes, 112, frame.cursor_trail_change_time);
    bytes
}

fn clamp_progress(progress: f32) -> f32 {
    if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn put_f32(bytes: &mut [u8; FX_DATA_BYTES], offset: usize, value: f32) {
    let sanitized = if value.is_finite() { value } else { 0.0 };
    bytes[offset..offset + 4].copy_from_slice(&sanitized.to_le_bytes());
}
