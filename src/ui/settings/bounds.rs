// SPDX-License-Identifier: GPL-3.0-or-later

//! Numeric bounds and opacity conversion helpers.

pub(super) fn opacity_percent(opacity: f32) -> u32 {
    (opacity * 100.0).round().clamp(20.0, 100.0) as u32
}

pub(super) fn bump(value: &mut u32, delta: i32, min: u32, max: u32) {
    let next = (i64::from(*value) + i64::from(delta)).clamp(i64::from(min), i64::from(max));
    *value = next as u32;
}

pub(super) fn bump_usize(value: &mut usize, delta: i32, max: usize) {
    let current = (*value).min(max) as i64;
    *value = (current + i64::from(delta)).clamp(0, max as i64) as usize;
}
