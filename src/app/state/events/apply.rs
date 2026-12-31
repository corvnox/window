// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel event application to pane and tab metadata.

use corvnox_kernel::CoreEvent;

use crate::clipboard::{Osc52Write, empty_read_reply, plan_osc52_read, plan_osc52_write};
use crate::config::ClipboardConfig;
use crate::effects::Event as EffectEvent;
use crate::panes::PaneId;

use super::report::{EventEffect, EventReport};
use super::sanitize::{sanitize_hyperlink, sanitize_optional, sanitize_title};
use super::types::{
    MAX_CWD_CHARS, MAX_NOTIFICATION_CHARS, ProgressState, ShellMarkState, TabEvents,
};

/// Applies one non-graphics kernel event to `meta` for `pane`.
pub(crate) fn apply_event(
    meta: &mut TabEvents,
    pane: PaneId,
    event: CoreEvent,
    clipboard: ClipboardConfig,
) -> EventReport {
    let mut report = EventReport::default();
    match event {
        CoreEvent::Bell => {
            meta.attention = true;
            report.dirty = true;
            report.effects.push(EventEffect::RequestAttention);
            report.effects.push(EventEffect::Effects(EffectEvent::Bell));
        }
        CoreEvent::TitleChanged(raw) => {
            if let Some(title) = sanitize_title(&raw) {
                report.title = Some(title);
                report.dirty = true;
            }
        }
        CoreEvent::CwdChanged(raw) => {
            meta.pane_mut(pane).cwd = sanitize_optional(&raw, MAX_CWD_CHARS);
            report.dirty = true;
        }
        CoreEvent::ClipboardRead { selection } => {
            if let Some(selection) = plan_osc52_read(selection, clipboard)
                && let Some(reply) = empty_read_reply(selection)
            {
                report.effects.push(EventEffect::Reply(reply));
            }
        }
        CoreEvent::ClipboardWrite { selection, payload } => {
            if let Osc52Write::Write(text) = plan_osc52_write(selection, &payload, clipboard) {
                report.effects.push(EventEffect::WriteClipboard(text));
            }
        }
        CoreEvent::Notification(raw) => {
            if let Some(text) = sanitize_optional(&raw, MAX_NOTIFICATION_CHARS) {
                meta.notification = Some(text);
                report.dirty = true;
            }
        }
        CoreEvent::Progress { state, percent } => {
            if state == 0 {
                meta.pane_mut(pane).progress = None;
                report.dirty = true;
            } else if (1..=4).contains(&state) {
                let percent = percent.filter(|value| *value <= 100);
                meta.pane_mut(pane).progress = Some(ProgressState { state, percent });
                report.dirty = true;
            }
        }
        CoreEvent::ShellMark { kind, exit_code } => {
            meta.pane_mut(pane).shell_mark = Some(ShellMarkState { kind, exit_code });
        }
        CoreEvent::Hyperlink { uri } => {
            meta.pane_mut(pane).hyperlink = sanitize_hyperlink(&uri);
        }
        CoreEvent::Graphics(_) | CoreEvent::Scroll { .. } => {}
    }
    report
}
