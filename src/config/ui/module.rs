// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-module explicit overrides (`[ui.modules]`).

use serde::{Deserialize, Serialize};

/// Per-module explicit overrides (`[ui.modules]`).
///
/// Unset (`None`) entries inherit the defaults of the selected skin, so
/// switching skins adopts that skin's module layout; explicit booleans pin a
/// module on or off regardless of the skin.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModuleConfig {
    /// Client-side titlebar module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub titlebar: Option<bool>,
    /// Tab strip module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_bar: Option<bool>,
    /// Actionable menu bar module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu_bar: Option<bool>,
    /// Bottom status bar module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_bar: Option<bool>,
    /// Left side panel module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sidebar: Option<bool>,
}
