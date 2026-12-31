// SPDX-License-Identifier: GPL-3.0-or-later

//! Command block history configuration (`[blocks]`).

use serde::{Deserialize, Serialize};

/// Bounded per-pane command block history from OSC 133 marks.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BlocksConfig {
    /// Keep command/output block history for new shell marks.
    pub enabled: bool,
    /// Maximum blocks retained per pane (`1..=4096`).
    pub max_blocks: usize,
}

impl Default for BlocksConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_blocks: 256,
        }
    }
}
