// SPDX-License-Identifier: GPL-3.0-or-later

//! Help and version output for the command-line interface.

use super::options::CliOptions;

impl CliOptions {
    /// Help text.
    #[must_use]
    pub const fn help() -> &'static str {
        "window - Corvnox Terminal desktop host\n\n\
Usage: window [--smoke] [--detached-tab] [--config <path>] [--help] [--version]\n\n\
Options:\n  \
--smoke            Initialize, render a smoke frame and exit\n  \
--detached-tab     Open as a detached tab window\n  \
--config <path>    Load and watch this TOML config file\n  \
-h, --help         Print this help\n  \
-V, --version      Print version\n"
    }

    /// Version text.
    #[must_use]
    pub fn version() -> String {
        format!("window {}\n", env!("CARGO_PKG_VERSION"))
    }
}
