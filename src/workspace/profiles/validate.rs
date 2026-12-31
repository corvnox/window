// SPDX-License-Identifier: GPL-3.0-or-later

//! Profile entry validation and secret-like env filtering.

use super::env::{is_sensitive, valid_env};
use crate::config::ProfileEntryConfig;

/// Validates a profile entry name, shell, cwd, theme and env allowlist.
#[must_use]
pub fn validate_profile(entry: &ProfileEntryConfig) -> Option<()> {
    if !valid_name(&entry.name) {
        return None;
    }
    if !printable(&entry.shell, 0, 512) {
        return None;
    }
    if let Some(cwd) = &entry.cwd
        && !printable(cwd, 1, 512)
    {
        return None;
    }
    if let Some(theme) = &entry.theme
        && !matches!(
            theme.as_str(),
            "berlin" | "london" | "dracula" | "solarized-dark"
        )
    {
        return None;
    }
    if entry.env_allowlist.len() > 32 {
        return None;
    }
    for name in &entry.env_allowlist {
        if !valid_env(name) || is_sensitive(name) {
            return None;
        }
    }
    Some(())
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
}

fn printable(value: &str, min: usize, max: usize) -> bool {
    let len = value.chars().count();
    len >= min && len <= max && !value.chars().any(char::is_control)
}
