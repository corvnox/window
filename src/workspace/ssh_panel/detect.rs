// SPDX-License-Identifier: GPL-3.0-or-later

//! Helper executable detection on PATH or explicit path.

use std::path::{Path, PathBuf};

/// Resolves the configured helper on PATH or as an executable absolute path.
#[must_use]
pub fn detect_helper(helper: &str) -> Option<PathBuf> {
    if helper.is_empty()
        || helper.chars().any(char::is_control)
        || helper.contains('/') && helper.contains("..")
    {
        return None;
    }
    let path = Path::new(helper);
    if path.is_absolute() || helper.contains('/') {
        return is_executable(path).then(|| path.to_path_buf());
    }
    let env_path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&env_path) {
        let candidate = dir.join(helper);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

pub(super) fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}
