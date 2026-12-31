// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell integration installer configuration (`[shell_integration]`).

use serde::{Deserialize, Serialize};

/// Shell/terminfo installation action options; files are copied from embedded
/// `corvnox-session` assets, never executed.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShellIntegrationConfig {
    /// Allow the install helper action from palette/shortcut.
    pub enabled: bool,
    /// Install shell scripts on the action.
    pub install_shell: bool,
    /// Install terminfo entries on the action.
    pub install_terminfo: bool,
    /// Optional shell script destination (defaults to XDG config `corvnox/shell`).
    pub shell_dir: Option<String>,
    /// Optional terminfo destination (defaults to `$TERMINFO`/`$HOME/.terminfo`).
    pub terminfo_dir: Option<String>,
}

impl Default for ShellIntegrationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            install_shell: true,
            install_terminfo: true,
            shell_dir: None,
            terminfo_dir: None,
        }
    }
}
