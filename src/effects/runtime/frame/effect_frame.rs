// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-frame effect frame inputs.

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
