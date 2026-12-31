// SPDX-License-Identifier: GPL-3.0-or-later

//! DPI-scaled logical pixel helper for scrollbar geometry.

pub(super) fn scaled(logical: f64, scale: f64, min: u32, max: u32) -> u32 {
    let max = max.max(min);
    if !logical.is_finite() || logical <= 0.0 || scale <= 0.0 {
        return min;
    }
    let value = (logical * scale).round();
    if value.is_finite() {
        (value.min(f64::from(max)) as u32).max(min)
    } else {
        min
    }
}
