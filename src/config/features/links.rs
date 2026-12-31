// SPDX-License-Identifier: GPL-3.0-or-later

//! Hyperlink policy configuration (`[links]`).

use serde::{Deserialize, Serialize};

/// Hyperlink hover, confirmation and scheme allowlist policy.
///
/// Links are never auto-opened; `require_confirmation` gates open/copy.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LinksConfig {
    /// Process OSC 8 hyperlink metadata and actions.
    pub enabled: bool,
    /// Require confirmation before opening or copying a link.
    pub require_confirmation: bool,
    /// Draw hover underline when a link is hovered.
    pub hover_underline: bool,
    /// Allowed lowercase URI schemes (`1..=8` entries).
    pub allowed_schemes: Vec<String>,
}

impl Default for LinksConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            require_confirmation: true,
            hover_underline: true,
            allowed_schemes: ["http", "https", "mailto"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
        }
    }
}
