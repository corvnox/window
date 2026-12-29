// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-frame effect inputs, uniform packing and process output selection.
//!
//! # Colour space assumptions
//!
//! The effect chain renders into textures using the target surface format.
//! When that format is an sRGB variant (for example `Rgba8UnormSrgb` or
//! `Bgra8UnormSrgb`) the GPU linearises texels on sample and encodes on write,
//! so WGSL math runs in linear light. With a non-sRGB format values are read
//! and written as stored. Cursor colours are passed through unchanged; the
//! caller should supply them in the same space it expects the shader to use.

/// Size in bytes of `FxData` as declared by the WGSL prelude.
pub const FX_DATA_BYTES: usize = 128;

/// Dynamic uniform offset stride. Uniform offsets must be 256-byte aligned.
pub const FX_DATA_SLOT_STRIDE: u64 = 256;

/// Inputs for one frame of post-processing.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectFrame {
    /// Monotonic scheduler clock in milliseconds.
    pub now_ms: u64,
    /// Application timestamp in seconds used for `fx.timestamp` and trail age.
    pub timestamp: f32,
    /// Cursor colour (`rgba`).
    pub cursor_color: [f32; 4],
    /// Cursor trail colour (`rgba`; alpha `<= 0` means use `cursor_color`).
    pub cursor_trail_color: [f32; 4],
    /// Current cursor trail rectangle in UV edges
    /// `[min_x, max_x, max_y, min_y]`.
    pub cursor_trail_edge: [f32; 4],
    /// Previous cursor trail rectangle in the same edge convention.
    pub cursor_trail_prev_edge: [f32; 4],
    /// Timestamp in seconds when the cursor trail last moved (`<= 0` disables).
    pub cursor_trail_change_time: f32,
    /// Mouse position in pixels.
    pub mouse_pos: [f32; 2],
}

impl Default for EffectFrame {
    fn default() -> Self {
        Self {
            now_ms: 0,
            timestamp: 0.0,
            cursor_color: [1.0, 1.0, 1.0, 1.0],
            cursor_trail_color: [0.0; 4],
            cursor_trail_edge: [0.0; 4],
            cursor_trail_prev_edge: [0.0; 4],
            cursor_trail_change_time: 0.0,
            mouse_pos: [0.0, 0.0],
        }
    }
}

impl EffectFrame {
    /// Creates a frame at `now_ms` with `timestamp` derived from milliseconds.
    #[must_use]
    pub fn new(now_ms: u64) -> Self {
        Self {
            now_ms,
            timestamp: now_ms as f32 / 1000.0,
            ..Self::default()
        }
    }
}

/// Result of [`crate::effects::EffectChain::process`].
#[derive(Clone, Copy, Debug)]
pub enum EffectOutput<'a> {
    /// No active group rendered; present the original scene texture.
    Input(&'a wgpu::TextureView),
    /// Present the internal offscreen texture produced by the chain.
    Chain(&'a wgpu::TextureView),
}

impl<'a> EffectOutput<'a> {
    /// View to present for this frame.
    #[must_use]
    pub const fn view(&self) -> &'a wgpu::TextureView {
        match self {
            Self::Input(view) | Self::Chain(view) => view,
        }
    }

    /// Whether the view is the untouched scene input.
    #[must_use]
    pub const fn is_input(&self) -> bool {
        matches!(self, Self::Input(_))
    }
}

/// Converts an sRGB 8-bit colour and linear alpha into the linear RGBA space
/// used by the offscreen scene/effect targets (`Rgba8UnormSrgb`).
#[must_use]
pub fn srgb8_to_linear(color: [u8; 3], alpha: f32) -> [f32; 4] {
    let channel = |value: u8| -> f32 {
        let c = f32::from(value) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let alpha = if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    };
    [
        channel(color[0]),
        channel(color[1]),
        channel(color[2]),
        alpha,
    ]
}

/// Converts premultiplied RGBA to straight RGBA (matches `fx_unpremultiply`).
#[must_use]
pub fn unpremultiply(color: [f32; 4]) -> [f32; 4] {
    let alpha = if color[3].is_finite() {
        color[3].clamp(0.0, 1.0)
    } else {
        0.0
    };
    if alpha > 0.0001 {
        [color[0] / alpha, color[1] / alpha, color[2] / alpha, alpha]
    } else {
        [0.0, 0.0, 0.0, alpha]
    }
}

/// Converts straight RGBA to premultiplied RGBA (matches `fx_premultiply`).
#[must_use]
pub fn premultiply(color: [f32; 4]) -> [f32; 4] {
    let alpha = if color[3].is_finite() {
        color[3].clamp(0.0, 1.0)
    } else {
        0.0
    };
    let component = |value: f32| {
        if value.is_finite() {
            value.max(0.0) * alpha
        } else {
            0.0
        }
    };
    [
        component(color[0]),
        component(color[1]),
        component(color[2]),
        alpha,
    ]
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn read_f32(bytes: &[u8; FX_DATA_BYTES], offset: usize) -> f32 {
        let mut raw = [0_u8; 4];
        raw.copy_from_slice(&bytes[offset..offset + 4]);
        f32::from_le_bytes(raw)
    }

    #[test]
    fn fx_data_layout_matches_prelude_documentation() {
        let frame = EffectFrame {
            now_ms: 1234,
            timestamp: 1.5,
            cursor_color: [0.1, 0.2, 0.3, 0.4],
            cursor_trail_color: [0.5, 0.6, 0.7, 0.8],
            cursor_trail_edge: [0.01, 0.02, 0.03, 0.04],
            cursor_trail_prev_edge: [0.05, 0.06, 0.07, 0.08],
            cursor_trail_change_time: 1.25,
            mouse_pos: [320.0, 240.0],
        };
        let packed = pack_fx_data(&frame, 0.75, 0.5, [800.0, 600.0]);
        assert_eq!(read_f32(&packed, 0), 800.0);
        assert_eq!(read_f32(&packed, 4), 600.0);
        assert_eq!(read_f32(&packed, 8), 1.5);
        assert_eq!(read_f32(&packed, 12), 0.75);
        assert_eq!(read_f32(&packed, 16), 0.5);
        assert!(packed[20..32].iter().all(|byte| *byte == 0));
        assert_eq!(read_f32(&packed, 32), 0.1);
        assert_eq!(read_f32(&packed, 44), 0.4);
        assert_eq!(read_f32(&packed, 48), 0.5);
        assert_eq!(read_f32(&packed, 60), 0.8);
        assert_eq!(read_f32(&packed, 64), 320.0);
        assert_eq!(read_f32(&packed, 68), 240.0);
        assert!(packed[72..80].iter().all(|byte| *byte == 0));
        assert_eq!(read_f32(&packed, 80), 0.01);
        assert_eq!(read_f32(&packed, 92), 0.04);
        assert_eq!(read_f32(&packed, 96), 0.05);
        assert_eq!(read_f32(&packed, 108), 0.08);
        assert_eq!(read_f32(&packed, 112), 1.25);
        assert!(packed[116..128].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn pack_sanitizes_non_finite_and_clamps_progress() {
        let frame = EffectFrame {
            timestamp: f32::NAN,
            cursor_color: [f32::INFINITY, 0.0, 0.0, 1.0],
            ..EffectFrame::default()
        };
        let packed = pack_fx_data(&frame, 2.5, f32::NEG_INFINITY, [10.0, 20.0]);
        assert_eq!(read_f32(&packed, 8), 0.0);
        assert_eq!(read_f32(&packed, 12), 1.0);
        assert_eq!(read_f32(&packed, 16), 0.0);
        assert_eq!(read_f32(&packed, 32), 0.0);
    }

    #[test]
    fn frame_new_derives_timestamp_from_ms() {
        let frame = EffectFrame::new(2500);
        assert_eq!(frame.now_ms, 2500);
        assert!((frame.timestamp - 2.5).abs() < 1.0e-6);
    }

    #[test]
    fn premultiply_and_unpremultiply_roundtrip_straight_colors() {
        let straight = [0.25_f32, 0.5, 1.0, 0.5];
        let premultiplied = premultiply(straight);
        assert!((premultiplied[0] - 0.125).abs() < 1.0e-6);
        assert!((premultiplied[1] - 0.25).abs() < 1.0e-6);
        assert!((premultiplied[2] - 0.5).abs() < 1.0e-6);
        assert!((premultiplied[3] - 0.5).abs() < 1.0e-6);
        let roundtrip = unpremultiply(premultiplied);
        for (got, want) in roundtrip.iter().zip(straight.iter()) {
            assert!((got - want).abs() < 1.0e-6);
        }
    }

    #[test]
    fn unpremultiply_handles_zero_and_transparent_pixels() {
        assert_eq!(unpremultiply([0.0, 0.0, 0.0, 0.0]), [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(
            unpremultiply([0.5, 0.25, 0.0, 0.0]),
            [0.0, 0.0, 0.0, 0.0],
            "premultiplied colour with zero alpha carries no straight rgb"
        );
        assert_eq!(premultiply([0.8, 0.4, 0.2, 0.0]), [0.0, 0.0, 0.0, 0.0]);
        // Non-finite components are sanitized instead of propagating NaNs.
        assert_eq!(unpremultiply([f32::NAN, 0.0, 0.0, f32::NAN]), [0.0; 4]);
        assert_eq!(
            premultiply([f32::INFINITY, 0.0, 0.0, 0.5]),
            [0.0, 0.0, 0.0, 0.5]
        );
    }

    #[test]
    fn srgb8_to_linear_matches_transfer_function() {
        let white = srgb8_to_linear([255, 255, 255], 1.0);
        for channel in &white[..3] {
            assert!((channel - 1.0).abs() < 1.0e-6);
        }
        assert_eq!(white[3], 1.0);
        let black = srgb8_to_linear([0, 0, 0], 0.5);
        assert_eq!(black, [0.0, 0.0, 0.0, 0.5]);
        let mid = srgb8_to_linear([128, 128, 128], 1.0);
        assert!((mid[0] - 0.215_86).abs() < 1.0e-3);
        assert_eq!(srgb8_to_linear([255, 0, 0], f32::NAN)[3], 1.0);
        assert_eq!(srgb8_to_linear([255, 0, 0], 4.0)[3], 1.0);
    }
}
