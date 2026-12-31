// SPDX-License-Identifier: GPL-3.0-or-later

//! Logical to physical pixel scaling for tab geometry.

pub(super) fn scale_px(logical: u32, scale: f32) -> u32 {
    let value = (f64::from(logical) * f64::from(scale)).round();
    if value.is_finite() && value > 0.0 {
        value.min(f64::from(u32::MAX)) as u32
    } else {
        0
    }
}
