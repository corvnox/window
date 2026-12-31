// SPDX-License-Identifier: GPL-3.0-or-later

//! Link scheme allowlist policy.

use super::sanitize::sanitize_link_uri;
use crate::config::LinksConfig;

/// Link policy resolved from configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkPolicy {
    enabled: bool,
    require_confirmation: bool,
    hover_underline: bool,
    schemes: Vec<String>,
}

impl LinkPolicy {
    /// Builds a policy from `[links]` configuration.
    #[must_use]
    pub fn from_config(config: &LinksConfig) -> Self {
        Self {
            enabled: config.enabled,
            require_confirmation: config.require_confirmation,
            hover_underline: config.hover_underline,
            schemes: config
                .allowed_schemes
                .iter()
                .map(|scheme| scheme.to_ascii_lowercase())
                .collect(),
        }
    }

    /// Whether link actions are enabled.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Whether open/copy must be confirmed; links never auto-open.
    #[must_use]
    pub const fn requires_confirmation(&self) -> bool {
        self.require_confirmation
    }

    /// Whether hover underlines are enabled.
    #[must_use]
    pub const fn hover_underline(&self) -> bool {
        self.hover_underline
    }

    /// Validates and sanitizes `raw`; returns `None` when disabled/invalid or
    /// the scheme is not allowed.
    #[must_use]
    pub fn accept(&self, raw: &str) -> Option<String> {
        if !self.enabled {
            return None;
        }
        let uri = sanitize_link_uri(raw)?;
        let scheme = uri.split_once(':').map(|(scheme, _)| scheme)?;
        let allowed = self
            .schemes
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(scheme));
        allowed.then_some(uri)
    }
}
