// SPDX-License-Identifier: GPL-3.0-or-later

//! WGSL scalar formatting.

/// Formats a finite `f32` for WGSL, keeping a decimal point.
#[must_use]
pub fn format_wgsl_f32(value: f32) -> String {
    let mut rendered = format!("{value}");
    if value.is_finite() && !rendered.contains(['.', 'e', 'E']) {
        rendered.push_str(".0");
    }
    rendered
}
