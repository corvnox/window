// SPDX-License-Identifier: GPL-3.0-or-later

//! Default profile directory discovery.

use std::path::PathBuf;

/// Default profiles directory: `$XDG_CONFIG_HOME/corvnox/profiles` or
/// `$HOME/.config/corvnox/profiles`.
#[must_use]
pub fn default_profiles_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir).join("corvnox/profiles"));
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| PathBuf::from(home).join(".config/corvnox/profiles"))
}
