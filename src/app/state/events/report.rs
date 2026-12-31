// SPDX-License-Identifier: GPL-3.0-or-later

//! Side-effect plan and result types for kernel event application.

use crate::effects::Event as EffectEvent;

/// Host side effect selected by [`apply_event`](super::apply_event).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EventEffect {
    /// Write sanitized UTF-8 text to the system clipboard (OSC 52 write).
    WriteClipboard(String),
    /// Queue raw protocol reply bytes to the PTY (opt-in empty OSC 52 read).
    Reply(Vec<u8>),
    /// Request OS user attention (bell).
    RequestAttention,
    /// Forward an animation event to the effects scheduler.
    Effects(EffectEvent),
}

/// Result of applying one kernel event to tab/pane metadata.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct EventReport {
    /// Sanitized new tab title from `TitleChanged`.
    pub(crate) title: Option<String>,
    /// Whether visible chrome/status metadata changed.
    pub(crate) dirty: bool,
    /// Side effects for the pump to apply.
    pub(crate) effects: Vec<EventEffect>,
}
