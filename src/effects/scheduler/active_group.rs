// SPDX-License-Identifier: GPL-3.0-or-later

//! Snapshot of active groups exposed to the GPU runtime.

/// Snapshot of an active group used by the GPU runtime.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActiveGroup {
    /// Group index in its pipeline.
    pub index: usize,
    /// Curved animation progress in `0..=1`.
    pub progress: f32,
    /// Elapsed seconds since activation.
    pub elapsed_seconds: f32,
}
