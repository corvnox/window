// SPDX-License-Identifier: GPL-3.0-or-later

//! Helper detection, bounded `list`/`show` calls and connect argv planning.

use crate::config::SshPanelConfig;

use super::detect::detect_helper;
use super::model::SshProfile;
use super::run::run_helper;
use super::validate::{sanitize_detail, valid_profile_name};

/// Runs `helper list` if spawning/network capability gates allow; returns
/// sanitized unique profile names bounded by `max_profiles`.
pub fn list_profiles(config: &SshPanelConfig) -> Result<Vec<SshProfile>, String> {
    if !config.enabled || !config.allow_spawn {
        return Err("ssh panel capability disabled".to_owned());
    }
    let helper = detect_helper(&config.helper).ok_or_else(|| "helper not found".to_owned())?;
    let output = run_helper(
        &helper,
        &["list"],
        config.timeout_ms,
        config.max_output_bytes,
    )?;
    Ok(parse_profiles(&output, config.max_profiles))
}

/// Runs `helper show <profile>` returning a sanitized bounded detail string.
pub fn show_profile(config: &SshPanelConfig, profile: &str) -> Result<String, String> {
    if !config.enabled || !config.allow_spawn || !config.allow_network {
        return Err("ssh panel capability disabled".to_owned());
    }
    if !valid_profile_name(profile) {
        return Err("invalid profile name".to_owned());
    }
    let helper = detect_helper(&config.helper).ok_or_else(|| "helper not found".to_owned())?;
    let output = run_helper(
        &helper,
        &["show", profile],
        config.timeout_ms,
        config.max_output_bytes,
    )?;
    Ok(sanitize_detail(&output, 512))
}

/// Explicit argv for opening a tab running `helper connect <profile>`.
pub fn connect_args(config: &SshPanelConfig, profile: &str) -> Option<Vec<String>> {
    if !config.enabled || !config.allow_spawn || !config.allow_network {
        return None;
    }
    valid_profile_name(profile).then(|| vec!["connect".to_owned(), profile.to_owned()])
}

fn parse_profiles(output: &str, max_profiles: usize) -> Vec<SshProfile> {
    let mut names: Vec<String> = Vec::new();
    for line in output.lines() {
        let name = sanitize_detail(line.trim(), 64);
        if name.is_empty() || name.contains(char::is_whitespace) || !valid_profile_name(&name) {
            continue;
        }
        if !names.contains(&name) {
            names.push(name);
        }
        if names.len() >= max_profiles {
            break;
        }
    }
    names
        .into_iter()
        .map(|name| SshProfile { name, detail: None })
        .collect()
}
