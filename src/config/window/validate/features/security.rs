// SPDX-License-Identifier: GPL-3.0-or-later

//! Link, notification, SSH and plugin security-related validation.

use super::super::super::schema::WindowConfig;
use crate::config::ConfigError;

fn valid_scheme(scheme: &str) -> bool {
    let mut chars = scheme.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    scheme.len() <= 16
        && first.is_ascii_lowercase()
        && chars.all(|ch| {
            ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '+' | '-' | '.')
        })
}

pub(super) fn validate(config: &WindowConfig) -> Result<(), ConfigError> {
    let schemes = &config.links.allowed_schemes;
    if schemes.is_empty() || schemes.len() > 8 {
        return Err(ConfigError::new(
            "links.allowed_schemes must have 1..=8 entries",
        ));
    }
    for scheme in schemes {
        if !valid_scheme(scheme) {
            return Err(ConfigError::new(format!(
                "links.allowed_schemes entry must be lowercase ascii scheme, got {scheme:?}"
            )));
        }
    }
    let ssh = &config.ssh_panel;
    if ssh.timeout_ms < 100 || ssh.timeout_ms > 10_000 {
        return Err(ConfigError::new(format!(
            "ssh_panel.timeout_ms must be in 100..=10000, got {}",
            ssh.timeout_ms
        )));
    }
    if ssh.max_profiles < 1 || ssh.max_profiles > 64 {
        return Err(ConfigError::new(format!(
            "ssh_panel.max_profiles must be in 1..=64, got {}",
            ssh.max_profiles
        )));
    }
    if ssh.max_output_bytes < 1024 || ssh.max_output_bytes > 262_144 {
        return Err(ConfigError::new(format!(
            "ssh_panel.max_output_bytes must be in 1024..=262144, got {}",
            ssh.max_output_bytes
        )));
    }
    let plugins = &config.plugins;
    if plugins.max_surfaces < 1 || plugins.max_surfaces > 32 {
        return Err(ConfigError::new("plugins.max_surfaces must be in 1..=32"));
    }
    if plugins.max_widgets < 1 || plugins.max_widgets > 64 {
        return Err(ConfigError::new("plugins.max_widgets must be in 1..=64"));
    }
    if plugins.surfaces.len() > plugins.max_surfaces {
        return Err(ConfigError::new(
            "plugins.surfaces exceeds plugins.max_surfaces",
        ));
    }
    for surface in &plugins.surfaces {
        if !matches!(surface.as_str(), "status" | "sidebar" | "overlay") {
            return Err(ConfigError::new(format!(
                "plugins.surfaces entry must be status, sidebar or overlay, got {surface:?}"
            )));
        }
    }
    Ok(())
}
