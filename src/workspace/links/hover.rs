// SPDX-License-Identifier: GPL-3.0-or-later

//! Hover state for a link under the pointer.

use super::policy::LinkPolicy;

/// Hover state for a link under the pointer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkHover {
    uri: Option<String>,
}

impl LinkHover {
    /// Shows hover underline state for a sanitized URI.
    pub fn set(&mut self, uri: Option<String>) {
        self.uri = uri;
    }

    /// Clears hover state.
    pub fn clear(&mut self) {
        self.uri = None;
    }

    /// Current hovered URI.
    #[must_use]
    pub fn uri(&self) -> Option<&str> {
        self.uri.as_deref()
    }

    /// Whether underline should be painted given `policy`.
    #[must_use]
    pub fn underline(&self, policy: &LinkPolicy) -> bool {
        self.uri.is_some() && policy.hover_underline()
    }
}
