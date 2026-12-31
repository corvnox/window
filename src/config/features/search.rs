// SPDX-License-Identifier: GPL-3.0-or-later

//! History search defaults (`[search]`).

use serde::{Deserialize, Serialize};

/// Default search filters and match bounds.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SearchConfig {
    /// Start searches case-sensitive.
    pub default_case_sensitive: bool,
    /// Start searches requiring whole-word boundaries.
    pub default_whole_word: bool,
    /// Maximum navigable/highlightable matches (`16..=8192`).
    pub max_matches: usize,
}

impl Default for SearchConfig {
    fn default() -> Self {
        Self {
            default_case_sensitive: true,
            default_whole_word: false,
            max_matches: 2048,
        }
    }
}
