// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsed command-line option container.

use std::path::PathBuf;

/// Parsed command-line options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliOptions {
    /// Exit after initializing window, GPU and one rendered frame.
    pub smoke: bool,
    /// Explicit configuration path; defaults to `$XDG_CONFIG_HOME`/`$HOME`
    /// when absent.
    pub config: Option<PathBuf>,
    /// Open as a detached window tab (used by tab tear-off).
    pub detached_tab: bool,
    /// Print help and exit.
    pub help: bool,
    /// Print version and exit.
    pub version: bool,
}
