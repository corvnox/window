// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell integration install helper using `corvnox-session` embedded assets.

use std::path::{Path, PathBuf};

use corvnox_session::shell::{
    default_shell_dir, default_terminfo_dir, install_shell, install_terminfo,
};

use crate::config::ShellIntegrationConfig;

/// Sanitized summary of an install action.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShellInstallSummary {
    /// Installed/unchanged shell directory, when installed.
    pub shell_dir: Option<PathBuf>,
    /// Number of shell files processed.
    pub shell_files: usize,
    /// Installed terminfo directory, when installed.
    pub terminfo_dir: Option<PathBuf>,
    /// Number of terminfo files processed.
    pub terminfo_files: usize,
    /// Sanitized notes (no file contents or secrets).
    pub notes: Vec<String>,
}

impl ShellInstallSummary {
    /// Compact status line for notifications/status bar.
    #[must_use]
    pub fn status_line(&self) -> String {
        format!(
            "shell integration: {} shell files, {} terminfo files",
            self.shell_files, self.terminfo_files
        )
    }
}

/// Installs configured shell scripts/terminfo entries from embedded assets.
///
/// Never executes installed files; destination paths come from config or
/// session defaults and are validated by the session installer.
pub fn install_shell_integration(
    config: &ShellIntegrationConfig,
) -> Result<ShellInstallSummary, String> {
    if !config.enabled {
        return Err("shell integration install disabled".to_owned());
    }
    if !config.install_shell && !config.install_terminfo {
        return Err("nothing selected to install".to_owned());
    }
    let mut summary = ShellInstallSummary::default();
    if config.install_shell {
        let dir = match &config.shell_dir {
            Some(dir) => PathBuf::from(dir),
            None => default_shell_dir().map_err(|error| error.to_string())?,
        };
        let report = install_shell(Path::new(&dir)).map_err(|error| error.to_string())?;
        summary.shell_files = report.files.len();
        summary.shell_dir = Some(report.directory);
        summary
            .notes
            .extend(report.notes.into_iter().map(|note| sanitize(&note, 160)));
    }
    if config.install_terminfo {
        let dir = match &config.terminfo_dir {
            Some(dir) => PathBuf::from(dir),
            None => default_terminfo_dir().map_err(|error| error.to_string())?,
        };
        let report = install_terminfo(Path::new(&dir)).map_err(|error| error.to_string())?;
        summary.terminfo_files = report.files.len();
        summary.terminfo_dir = Some(report.directory);
        summary
            .notes
            .extend(report.notes.into_iter().map(|note| sanitize(&note, 160)));
    }
    Ok(summary)
}

fn sanitize(raw: &str, max: usize) -> String {
    raw.chars()
        .filter(|ch| !ch.is_control())
        .take(max)
        .collect()
}
