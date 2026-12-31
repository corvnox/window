// SPDX-License-Identifier: GPL-3.0-or-later

//! Divider hit-testing helper.

use super::handle::DividerHandle;

/// Finds the first divider handle containing content-local point `(x, y)`.
#[must_use]
pub fn hit_divider(handles: &[DividerHandle], x: f64, y: f64) -> Option<usize> {
    handles
        .iter()
        .position(|handle| handle.rect.contains_point(x, y))
}
