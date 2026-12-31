// SPDX-License-Identifier: GPL-3.0-or-later

//! Configurable shortcut bindings (`[[shortcuts.bindings]]`).

use serde::{Deserialize, Serialize};

/// Maximum shortcut overrides accepted in configuration.
pub const MAX_SHORTCUT_BINDINGS: usize = 32;
/// Maximum characters in a shortcut chord string.
pub const MAX_SHORTCUT_CHARS: usize = 64;

/// One configurable shortcut override.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShortcutBindingConfig {
    /// Action name (CamelCase, e.g. `NewTab` or `CopyMode`).
    pub action: String,
    /// Chord such as `Ctrl+Shift+Y` or `F12`.
    pub keys: String,
}

/// Shortcut override table.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShortcutsConfig {
    /// Enable configured shortcut overrides and model.
    pub enabled: bool,
    /// Overrides checked before built-in bindings.
    pub bindings: Vec<ShortcutBindingConfig>,
}

impl Default for ShortcutsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            bindings: Vec::new(),
        }
    }
}
