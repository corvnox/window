// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use super::parse::MAX_CONFIG_PATH_BYTES;
use super::*;
use crate::error::WindowError;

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
    assert!(parse(&["--detached-tab"]).expect("detached").detached_tab);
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
