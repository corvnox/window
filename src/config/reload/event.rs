// SPDX-License-Identifier: GPL-3.0-or-later

//! Outcome of polling a [`super::ConfigReloader`].

use crate::config::WindowConfig;

/// Outcome of polling a [`super::ConfigReloader`].
///
/// `Applied` carries the complete config by value so callers can swap their
/// active config directly; the size difference between variants is intentional.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum ReloadEvent {
    /// The watched state did not change since the previous poll.
    Unchanged,
    /// A new valid configuration was loaded and became the current config.
    Applied(WindowConfig),
    /// The file failed to reload; the previous good config stays current.
    /// `first_report` is true once per distinct error message so callers can
    /// log the failure without spamming.
    Error {
        /// Human-readable configuration error.
        message: String,
        /// Whether this is the first poll that reported this message.
        first_report: bool,
    },
}
