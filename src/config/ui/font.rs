// SPDX-License-Identifier: GPL-3.0-or-later

//! System font and fallback terminal font options (`[font]`).

use serde::{Deserialize, Serialize};

/// System font and fallback terminal font options (`[font]`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FontConfig {
    /// Font size in logical pixels used for system font rasterization and
    /// metrics; the built-in bitmap fallback keeps its own cell geometry.
    pub size: u32,
    /// Use the system monospace font engine when available; false keeps the
    /// built-in bitmap font. The deprecated top-level `use_system_font` key
    /// overrides this value when present.
    pub use_system: bool,
    /// Optional font family preference matched case-insensitively against
    /// system filenames and family names; falls back to system discovery when
    /// unset, unmatched, or unloadable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// Optional explicit TTF/OTF/TTC font file path; takes precedence over
    /// `family` and falls back to system discovery when unloadable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            size: 12,
            use_system: true,
            family: None,
            path: None,
        }
    }
}
