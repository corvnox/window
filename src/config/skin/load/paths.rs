// SPDX-License-Identifier: GPL-3.0-or-later

//! Loader constants and default skins directory discovery.

use std::path::PathBuf;

/// Maximum number of `*.toml` skin files accepted from the user directory.
pub const MAX_SKIN_FILES: usize = 64;

/// Maximum size in bytes of one custom skin TOML file (64 KiB).
pub const MAX_SKIN_FILE_BYTES: usize = 64 * 1024;

/// Hard cap on directory entries inspected before sorting candidates.
pub(super) const MAX_DIR_ENTRIES: usize = 4096;

/// Default user skins directory: `$XDG_CONFIG_HOME/corvnox/skins` or
/// `$HOME/.config/corvnox/skins`.
#[must_use]
pub fn default_skins_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir).join("corvnox").join("skins"));
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("corvnox")
                .join("skins")
        })
}
