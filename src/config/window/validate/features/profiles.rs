// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal profile entry validation and secret-like env rejection.

use crate::config::{ConfigError, ProfileEntryConfig, ProfilesConfig};

use super::text::printable;

pub(super) fn validate(profiles: &ProfilesConfig) -> Result<(), ConfigError> {
    if profiles.max_profiles < 1 || profiles.max_profiles > 64 {
        return Err(ConfigError::new("profiles.max_profiles must be in 1..=64"));
    }
    if profiles.max_file_bytes < 256 || profiles.max_file_bytes > 65_536 {
        return Err(ConfigError::new(
            "profiles.max_file_bytes must be in 256..=65536",
        ));
    }
    if let Some(dir) = &profiles.directory {
        printable("profiles.directory", dir, 1, 512)?;
    }
    if profiles.entries.len() > profiles.max_profiles {
        return Err(ConfigError::new(
            "profiles.entries exceeds profiles.max_profiles",
        ));
    }
    for (index, entry) in profiles.entries.iter().enumerate() {
        validate_entry(index, entry)?;
    }
    Ok(())
}

fn validate_entry(index: usize, entry: &ProfileEntryConfig) -> Result<(), ConfigError> {
    printable(
        &format!("profiles.entries[{index}].name"),
        &entry.name,
        1,
        64,
    )?;
    if !entry
        .name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
    {
        return Err(ConfigError::new(format!(
            "profiles.entries[{index}].name must use ascii alphanumeric, '_' or '-'"
        )));
    }
    printable(
        &format!("profiles.entries[{index}].shell"),
        &entry.shell,
        0,
        512,
    )?;
    if let Some(cwd) = &entry.cwd {
        printable(&format!("profiles.entries[{index}].cwd"), cwd, 1, 512)?;
    }
    if let Some(theme) = &entry.theme
        && !matches!(
            theme.as_str(),
            "berlin" | "london" | "dracula" | "solarized-dark"
        )
    {
        return Err(ConfigError::new(format!(
            "profiles.entries[{index}].theme must be a known preset, got {theme:?}"
        )));
    }
    validate_env(index, &entry.env_allowlist)
}

fn validate_env(index: usize, names: &[String]) -> Result<(), ConfigError> {
    if names.len() > 32 {
        return Err(ConfigError::new(format!(
            "profiles.entries[{index}].env_allowlist must have at most 32 names"
        )));
    }
    for name in names {
        let mut chars = name.chars();
        let valid = matches!(chars.next(), Some(ch) if ch.is_ascii_alphabetic() || ch == '_')
            && name.len() <= 64
            && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        let sensitive = [
            "SECRET",
            "TOKEN",
            "PASSWORD",
            "PASSWD",
            "CREDENTIAL",
            "PRIVATE",
        ]
        .iter()
        .any(|needle| name.to_ascii_uppercase().contains(needle));
        if !valid || sensitive {
            return Err(ConfigError::new(format!(
                "profiles.entries[{index}].env_allowlist entry {name:?} is invalid or secret-like"
            )));
        }
    }
    Ok(())
}
