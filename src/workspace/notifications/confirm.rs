// SPDX-License-Identifier: GPL-3.0-or-later

//! Unified confirmation state for links, dropped files and SSH connects.

use super::dropped::format_dropped_files;
use super::summary::summarize;

/// Payload confirmed by the modal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmKind {
    /// Open a sanitized hyperlink.
    OpenLink(String),
    /// Copy a sanitized hyperlink.
    CopyLink(String),
    /// Paste quoted dropped file paths.
    DroppedFiles(String),
    /// Connect an SSH helper profile (resolved command).
    SshConnect {
        /// Helper executable path.
        helper: String,
        /// Profile name.
        profile: String,
    },
    /// Install shell integration to configured directories.
    InstallShell,
}

/// Key handling result of the confirmation modal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmOutcome {
    /// No confirmation open.
    None,
    /// Confirmation consumed the key without resolving.
    Handled,
    /// User confirmed the pending payload.
    Confirmed(ConfirmKind),
    /// User cancelled.
    Cancelled,
}

/// Pending confirmation modal with sanitized summary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfirmState {
    pub(super) pending: Option<(ConfirmKind, String)>,
}

impl ConfirmState {
    /// Whether a confirmation is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.pending.is_some()
    }

    /// Sanitized summary shown in the modal.
    #[must_use]
    pub fn summary(&self) -> &str {
        self.pending
            .as_ref()
            .map_or("", |(_, summary)| summary.as_str())
    }

    /// Opens a confirmation with a sanitized summary derived from `kind`.
    pub fn open(&mut self, kind: ConfirmKind) {
        let summary = summarize(&kind);
        self.pending = Some((kind, summary));
    }

    /// Opens a confirmation for dropped files.
    pub fn open_dropped(&mut self, paths: &[String]) -> bool {
        let Some(formatted) = format_dropped_files(paths) else {
            return false;
        };
        self.open(ConfirmKind::DroppedFiles(formatted));
        true
    }
}
