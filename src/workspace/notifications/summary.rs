// SPDX-License-Identifier: GPL-3.0-or-later

//! Sanitized confirmation summaries.

use super::confirm::ConfirmKind;

/// Maximum confirmation summary characters.
pub const MAX_CONFIRM_CHARS: usize = 512;

pub(super) fn summarize(kind: &ConfirmKind) -> String {
    let raw = match kind {
        ConfirmKind::OpenLink(uri) => format!("Open link: {uri}"),
        ConfirmKind::CopyLink(uri) => format!("Copy link: {uri}"),
        ConfirmKind::DroppedFiles(text) => format!("Paste dropped files: {text}"),
        ConfirmKind::SshConnect { helper, profile } => {
            format!("Connect SSH profile {profile} via {helper}")
        }
        ConfirmKind::InstallShell => "Install shell integration assets".to_owned(),
    };
    raw.chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{2028}'..='\u{202E}' | '\u{2066}'..='\u{206F}')
        })
        .take(MAX_CONFIRM_CHARS)
        .collect()
}
