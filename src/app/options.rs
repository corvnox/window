// SPDX-License-Identifier: GPL-3.0-or-later

//! Startup options for the desktop host.

use std::path::PathBuf;

/// Startup options for the desktop host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppOptions {
    /// Initialize window/GPU/PTY, render a frame, and exit for smoke verification.
    pub smoke: bool,
    /// Explicit config path; uses the default path when `None`.
    pub config: Option<PathBuf>,
    /// Open as a detached tab window (tab tear-off).
    pub detached_tab: bool,
}
