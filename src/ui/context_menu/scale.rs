// SPDX-License-Identifier: GPL-3.0-or-later

//! DPI-scaled logical pixel helper for context menu geometry.

pub(super) fn scaled(logical: f64, scale: f64, min: u32, max: u32) -> u32 {
    let value = (logical * scale).round();
    if value.is_finite() && value >= 1.0 {
        (value.min(f64::from(max)) as u32).max(min.min(max))
    } else {
        min.min(max).max(1)
    }
}
