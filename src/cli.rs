// SPDX-License-Identifier: GPL-3.0-or-later

//! Command-line parsing for the window host.

use std::path::PathBuf;

use crate::error::WindowError;

/// Maximum accepted `--config` path length in bytes.
const MAX_CONFIG_PATH_BYTES: usize = 4096;

/// Parsed command-line options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliOptions {
    /// Exit after initializing window, GPU and one rendered frame.
    pub smoke: bool,
    /// Explicit configuration path; defaults to `$XDG_CONFIG_HOME`/`$HOME`
    /// when absent.
    pub config: Option<PathBuf>,
    /// Print help and exit.
    pub help: bool,
    /// Print version and exit.
    pub version: bool,
}

impl CliOptions {
    /// Parses process arguments (without argv[0]).
    pub fn parse(args: &[String]) -> Result<Self, WindowError> {
        let mut options = Self::default();
        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--smoke" => options.smoke = true,
                "--config" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| WindowError::Usage("--config requires a path".to_owned()))?;
                    set_config_path(&mut options, value)?;
                }
                "--help" | "-h" => options.help = true,
                "--version" | "-V" => options.version = true,
                other => {
                    if let Some(value) = other.strip_prefix("--config=") {
                        set_config_path(&mut options, value)?;
                    } else {
                        return Err(WindowError::Usage(format!("unknown argument {other:?}")));
                    }
                }
            }
        }
        Ok(options)
    }

    /// Help text.
    #[must_use]
    pub const fn help() -> &'static str {
        "window - Corvnox Terminal desktop host\n\n\
Usage: window [--smoke] [--config <path>] [--help] [--version]\n\n\
Options:\n  \
--smoke            Initialize, render a smoke frame and exit\n  \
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

fn set_config_path(options: &mut CliOptions, value: &str) -> Result<(), WindowError> {
    if value.is_empty() {
        return Err(WindowError::Usage(
            "--config requires a non-empty path".to_owned(),
        ));
    }
    if value.len() > MAX_CONFIG_PATH_BYTES {
        return Err(WindowError::Usage(format!(
            "--config path exceeds {MAX_CONFIG_PATH_BYTES} bytes"
        )));
    }
    if value.chars().any(char::is_control) {
        return Err(WindowError::Usage(
            "--config path must not contain control characters".to_owned(),
        ));
    }
    options.config = Some(PathBuf::from(value));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<CliOptions, WindowError> {
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        CliOptions::parse(&args)
    }

    #[test]
    fn defaults_and_flags_parse() {
        assert_eq!(parse(&[]).expect("empty"), CliOptions::default());
        let options = parse(&["--smoke", "-h"]).expect("smoke help");
        assert!(options.smoke);
        assert!(options.help);
        assert_eq!(options.config, None);
        let options = parse(&["--version"]).expect("version");
        assert!(options.version);
    }

    #[test]
    fn config_path_accepts_separate_and_equals_forms() {
        let path = "/tmp/some dir/window.conf";
        let options = parse(&["--config", path]).expect("separate");
        assert_eq!(options.config, Some(PathBuf::from(path)));
        let options = parse(&[&format!("--config={path}"), "--smoke"]).expect("equals");
        assert_eq!(options.config, Some(PathBuf::from(path)));
        assert!(options.smoke);
        let last = parse(&["--config", "a.conf", "--config=b.conf"]).expect("last wins");
        assert_eq!(last.config, Some(PathBuf::from("b.conf")));
    }

    #[test]
    fn config_path_errors_are_usage_errors() {
        assert!(matches!(parse(&["--config"]), Err(WindowError::Usage(_))));
        assert!(matches!(
            parse(&["--config", ""]),
            Err(WindowError::Usage(_))
        ));
        assert!(matches!(parse(&["--config="]), Err(WindowError::Usage(_))));
        assert!(matches!(
            parse(&["--config", "bad\npath"]),
            Err(WindowError::Usage(_))
        ));
        let too_long = "x".repeat(MAX_CONFIG_PATH_BYTES + 1);
        assert!(matches!(
            parse(&["--config", &too_long]),
            Err(WindowError::Usage(_))
        ));
        assert!(matches!(parse(&["--nope"]), Err(WindowError::Usage(_))));
    }

    #[test]
    fn help_and_version_describe_the_new_flag() {
        let help = CliOptions::help();
        assert!(help.contains("Usage: window"));
        assert!(help.contains("--config <path>"));
        assert!(help.contains("--smoke"));
        assert!(CliOptions::version().starts_with("window "));
    }
}
