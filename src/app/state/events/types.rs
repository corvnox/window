// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded metadata types kept per tab and pane.

use std::collections::HashMap;

use corvnox_kernel::ShellMarkKind;

use crate::panes::PaneId;

/// Maximum tab title characters kept by the host.
pub(crate) const MAX_TITLE_CHARS: usize = 256;
/// Maximum working-directory characters kept per pane.
pub(crate) const MAX_CWD_CHARS: usize = 1024;
/// Maximum notification characters kept per tab.
pub(crate) const MAX_NOTIFICATION_CHARS: usize = 256;
/// Maximum hyperlink URI characters kept per pane.
pub(crate) const MAX_HYPERLINK_CHARS: usize = 1024;

/// Bounded OSC 9;4 progress state for one pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ProgressState {
    /// Progress state `1..=4` (1 normal, 2 error, 3 busy, 4 warning).
    pub(crate) state: u8,
    /// Optional percent `0..=100`.
    pub(crate) percent: Option<u8>,
}

/// Latest OSC 133 shell mark for one pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ShellMarkState {
    /// Mark kind.
    pub(crate) kind: ShellMarkKind,
    /// Exit code reported with `CommandEnd`, when parseable.
    pub(crate) exit_code: Option<i32>,
}

/// Metadata associated with one pane.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PaneEvents {
    /// Latest sanitized working directory.
    pub(crate) cwd: Option<String>,
    /// Active progress report, cleared by state `0`.
    pub(crate) progress: Option<ProgressState>,
    /// Latest shell mark and exit code.
    pub(crate) shell_mark: Option<ShellMarkState>,
    /// Latest sanitized hyperlink target; never auto-opened.
    pub(crate) hyperlink: Option<String>,
}

/// Metadata associated with one tab.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TabEvents {
    pub(super) panes: HashMap<PaneId, PaneEvents>,
    pub(super) attention: bool,
    pub(super) notification: Option<String>,
}
