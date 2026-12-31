// SPDX-License-Identifier: GPL-3.0-or-later

//! Default shader directory resolution.

use std::path::PathBuf;

/// Default user shader directory: `$XDG_CONFIG_HOME/corvnox/shaders` or
/// `$HOME/.config/corvnox/shaders`.
#[must_use]
pub fn default_shader_dir() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("corvnox").join("shaders"));
    }
    let home = std::env::var_os("HOME")?;
    if home.is_empty() {
        return None;
    }
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("corvnox")
            .join("shaders"),
    )
}
