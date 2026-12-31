// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal profile model and environment allowlist.

use super::env::is_sensitive;
use super::validate::validate_profile;
use crate::config::ProfileEntryConfig;

/// Sanitized terminal profile (no secrets, only env variable names).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Profile id.
    pub name: String,
    /// Shell program path/name; empty inherits `$SHELL`.
    pub shell: String,
    /// Optional working directory.
    pub cwd: Option<String>,
    /// Host environment variable names copied on spawn.
    pub env_allowlist: Vec<String>,
    /// Optional theme preset name.
    pub theme: Option<String>,
}

impl Profile {
    /// Builds a validated profile from a config entry.
    #[must_use]
    pub fn from_entry(entry: &ProfileEntryConfig) -> Option<Self> {
        validate_profile(entry)?;
        Some(Self {
            name: entry.name.clone(),
            shell: entry.shell.clone(),
            cwd: entry.cwd.clone(),
            env_allowlist: entry.env_allowlist.clone(),
            theme: entry.theme.clone(),
        })
    }

    /// Resolves allowlisted environment values from the host. Secret-like
    /// names are never returned.
    #[must_use]
    pub fn env_values(&self) -> Vec<(String, String)> {
        self.env_allowlist
            .iter()
            .filter(|name| !is_sensitive(name))
            .filter_map(|name| std::env::var(name).ok().map(|value| (name.clone(), value)))
            .collect()
    }
}

/// Ordered bounded collection of profiles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profiles {
    entries: Vec<Profile>,
}

impl Profiles {
    /// Creates profiles from already validated entries.
    #[must_use]
    pub fn new(entries: Vec<Profile>) -> Self {
        Self { entries }
    }

    /// Profiles in stable order.
    #[must_use]
    pub fn entries(&self) -> &[Profile] {
        &self.entries
    }

    /// Number of profiles.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no profiles exist.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Cycles the active profile index within bounds; returns new index.
    #[must_use]
    pub fn cycle(index: usize, count: usize) -> usize {
        if count == 0 { 0 } else { (index + 1) % count }
    }

    /// Profile at `index`, if present.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Profile> {
        self.entries.get(index)
    }
}
