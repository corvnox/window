// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line parsing for the window host.

use crate::error::WindowError;

/// Parsed command-line options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliOptions {
    /// Exit after initializing window, GPU and one rendered frame.
    pub smoke: bool,
    /// Print help and exit.
    pub help: bool,
    /// Print version and exit.
    pub version: bool,
}

impl CliOptions {
    /// Parses process arguments (without argv[0]).
    pub fn parse(args: &[String]) -> Result<Self, WindowError> {
        let mut options = Self::default();
        for arg in args {
            match arg.as_str() {
                "--smoke" => options.smoke = true,
                "--help" | "-h" => options.help = true,
                "--version" | "-V" => options.version = true,
                other => {
                    return Err(WindowError::Usage(format!("unknown argument {other:?}")));
                }
            }
        }
        Ok(options)
    }

    /// Help text.
    #[must_use]
    pub const fn help() -> &'static str {
        "window - Corvnox Terminal desktop host\n\nUsage: window [--smoke] [--help] [--version]\n"
    }

    /// Version text.
    #[must_use]
    pub fn version() -> String {
        format!("window {}\n", env!("CARGO_PKG_VERSION"))
    }
}
