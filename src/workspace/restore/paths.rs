// SPDX-License-Identifier: GPL-3.0-or-later

//! Restore file path discovery under XDG state.

use std::path::PathBuf;

/// Default restore path: `$XDG_STATE_HOME/corvnox/window.state` or
/// `$HOME/.local/state/corvnox/window.state`.
#[must_use]
pub fn default_state_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_STATE_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir).join("corvnox/window.state"));
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| PathBuf::from(home).join(".local/state/corvnox/window.state"))
}
