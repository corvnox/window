// SPDX-License-Identifier: GPL-3.0-or-later

//! Wheel delta accumulation and offset clamping.

/// Clamps a scrollback offset to the available history rows.
pub(crate) fn clamp_offset(offset: usize, max: usize) -> usize {
    offset.min(max)
}

/// Keeps a scrolled-up viewport anchored when new screen scrolls occur.
///
/// `delta_rows` is the kernel scroll delta (negative = content moved up).
/// Offsets at zero follow the live bottom and stay zero.
/// Accumulates fractional wheel lines and returns the new offset and remainder.
///
/// Overscroll at either endpoint drops the pending fraction so reversing the
/// wheel responds immediately.
pub(crate) fn accumulate_wheel(
    remainder: f64,
    delta: f64,
    offset: usize,
    max: usize,
) -> (usize, f64) {
    if max == 0 {
        return (0, 0.0);
    }
    if !delta.is_finite() {
        return (clamp_offset(offset, max), 0.0);
    }
    let remainder = if remainder.is_finite() {
        remainder
    } else {
        0.0
    };
    let total = remainder + delta;
    let whole = total.trunc();
    let mut next_remainder = total - whole;
    let mut next = if whole > 0.0 {
        offset.saturating_add(whole as usize)
    } else if whole < 0.0 {
        offset.saturating_sub((-whole) as usize)
    } else {
        offset
    };
    next = clamp_offset(next, max);
    if (next == 0 && next_remainder < 0.0) || (next == max && next_remainder > 0.0) {
        next_remainder = 0.0;
    }
    (next, next_remainder)
}
