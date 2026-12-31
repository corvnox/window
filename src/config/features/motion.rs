// SPDX-License-Identifier: GPL-3.0-or-later

//! Motion configuration (`[motion]`).

use serde::{Deserialize, Serialize};

/// Reduced-motion policy; fallback sets animation scale to zero.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MotionConfig {
    /// Respect reduced-motion request when computing animation scale.
    pub respect_reduced_motion: bool,
    /// User/system reduced-motion request.
    pub reduced: bool,
    /// Animation scale percentage (`0..=100`).
    pub scale_percent: u32,
}

impl Default for MotionConfig {
    fn default() -> Self {
        Self {
            respect_reduced_motion: true,
            reduced: false,
            scale_percent: 100,
        }
    }
}
