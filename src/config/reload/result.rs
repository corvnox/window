// SPDX-License-Identifier: GPL-3.0-or-later

//! Poll result type for configuration reloads.

use crate::config::{ConfigError, WindowConfig};

/// Result of [`super::ConfigWatcher::poll`].
///
/// `Reloaded` carries the complete config by value so callers can swap their
/// active config directly; the size difference between variants is intentional.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum ReloadResult {
    /// The watched state did not change since the previous poll.
    Unchanged,
    /// A new configuration was loaded, or defaults were restored because the
    /// file is missing.
    Reloaded(WindowConfig),
    /// The file could not be read or parsed. The watcher keeps its last
    /// successful fingerprint; callers keep their last good config.
    Error(ConfigError),
}

impl ReloadResult {
    /// Whether the poll reported no change.
    #[must_use]
    pub const fn is_unchanged(&self) -> bool {
        matches!(self, Self::Unchanged)
    }

    /// Returns the loaded config when the result is [`Self::Reloaded`].
    #[must_use]
    pub const fn config(&self) -> Option<&WindowConfig> {
        match self {
            Self::Reloaded(config) => Some(config),
            Self::Unchanged | Self::Error(_) => None,
        }
    }

    /// Returns the configuration error when the result is [`Self::Error`].
    #[must_use]
    pub const fn error(&self) -> Option<&ConfigError> {
        match self {
            Self::Error(error) => Some(error),
            Self::Unchanged | Self::Reloaded(_) => None,
        }
    }

    /// Consumes the result and returns the loaded config, if any.
    #[must_use]
    pub fn into_config(self) -> Option<WindowConfig> {
        match self {
            Self::Reloaded(config) => Some(config),
            Self::Unchanged | Self::Error(_) => None,
        }
    }
}
