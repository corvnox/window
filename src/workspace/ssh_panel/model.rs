// SPDX-License-Identifier: GPL-3.0-or-later

//! SSH panel state: helper availability, profile list and explicit capabilities.

use std::path::PathBuf;

use crate::config::SshPanelConfig;

/// One listed SSH helper profile (name only; no secrets).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshProfile {
    /// Profile id accepted by the helper.
    pub name: String,
    /// Optional sanitized detail from `show`.
    pub detail: Option<String>,
}

/// Optional SSH panel state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SshPanel {
    helper: Option<PathBuf>,
    pub(super) profiles: Vec<SshProfile>,
    pub(super) selected: usize,
    enabled: bool,
    allow_network: bool,
    allow_spawn: bool,
}

impl SshPanel {
    /// Detects the configured helper and prepares panel state.
    #[must_use]
    pub fn initialize(config: &SshPanelConfig) -> Self {
        let helper = if config.enabled {
            super::detect::detect_helper(&config.helper)
        } else {
            None
        };
        Self {
            helper,
            profiles: Vec::new(),
            selected: 0,
            enabled: config.enabled,
            allow_network: config.allow_network,
            allow_spawn: config.allow_spawn,
        }
    }

    /// Whether the panel is enabled in config.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Whether the helper executable was found.
    #[must_use]
    pub fn helper_available(&self) -> bool {
        self.helper.is_some()
    }

    /// Whether the panel is visible (enabled and helper installed).
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.enabled && self.helper.is_some()
    }

    /// Whether listing/spawning is permitted by explicit opt-in.
    #[must_use]
    pub const fn can_spawn(&self) -> bool {
        self.enabled && self.allow_spawn
    }

    /// Whether network capability is explicitly permitted.
    #[must_use]
    pub const fn can_network(&self) -> bool {
        self.enabled && self.allow_network
    }

    /// Whether connection requires both network and spawn capabilities.
    #[must_use]
    pub const fn can_connect(&self) -> bool {
        self.can_spawn() && self.can_network()
    }

    /// Listed profiles (bounded by loader).
    #[must_use]
    pub fn profiles(&self) -> &[SshProfile] {
        &self.profiles
    }
}
