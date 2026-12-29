// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel `CoreEvent` handling: bounded per-pane metadata and side-effect plans.
//!
//! All terminal output is untrusted. Text from the kernel is sanitized and
//! capped again here; protocol side effects (OSC 52 clipboard, user attention,
//! protocol replies) are returned as [`EventEffect`] values so the pump can
//! apply them without logging payloads. Hyperlinks are stored only: the host
//! never auto-opens them.

use std::collections::HashMap;

use corvnox_kernel::{CoreEvent, ShellMarkKind};

use crate::clipboard::{Osc52Write, empty_read_reply, plan_osc52_read, plan_osc52_write};
use crate::config::ClipboardConfig;
use crate::effects::Event as EffectEvent;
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
    panes: HashMap<PaneId, PaneEvents>,
    attention: bool,
    notification: Option<String>,
}

impl TabEvents {
    fn pane_mut(&mut self, pane: PaneId) -> &mut PaneEvents {
        self.panes.entry(pane).or_default()
    }

    /// Metadata for `pane`, if the pane has received any event.
    #[must_use]
    pub(crate) fn pane(&self, pane: PaneId) -> Option<&PaneEvents> {
        self.panes.get(&pane)
    }

    /// Drops metadata when a pane closes.
    pub(crate) fn remove_pane(&mut self, pane: PaneId) {
        self.panes.remove(&pane);
    }

    /// Whether a bell/attention request is pending for this tab.
    #[must_use]
    pub(crate) const fn attention(&self) -> bool {
        self.attention
    }

    /// Clears pending bell attention; returns whether it was set.
    pub(crate) fn clear_attention(&mut self) -> bool {
        let was = self.attention;
        self.attention = false;
        was
    }

    /// Latest bounded notification text for this tab.
    #[must_use]
    pub(crate) fn notification(&self) -> Option<&str> {
        self.notification.as_deref()
    }
}

/// Host side effect selected by [`apply_event`].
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

/// Sanitizes a title, returning `None` when nothing printable remains.
#[must_use]
pub(crate) fn sanitize_title(raw: &str) -> Option<String> {
    let text = sanitize_text(raw, MAX_TITLE_CHARS);
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn sanitize_optional(raw: &str, max_chars: usize) -> Option<String> {
    let text = sanitize_text(raw, max_chars);
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn sanitize_hyperlink(raw: &str) -> Option<String> {
    let uri = sanitize_optional(raw, MAX_HYPERLINK_CHARS)?;
    let colon = uri.find(':')?;
    let scheme = uri.get(..colon)?;
    if scheme.is_empty() || scheme.len() > 16 {
        return None;
    }
    let mut bytes = scheme.bytes();
    let first = bytes.next()?;
    if !first.is_ascii_alphabetic()
        || !bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
    {
        return None;
    }
    let allowed = scheme.eq_ignore_ascii_case("http")
        || scheme.eq_ignore_ascii_case("https")
        || scheme.eq_ignore_ascii_case("mailto");
    allowed.then_some(uri)
}

fn sanitize_text(raw: &str, max_chars: usize) -> String {
    raw.chars()
        .filter(|ch| {
            !ch.is_control()
                && !matches!(
                    ch,
                    '\u{200B}'..='\u{200F}'
                        | '\u{2028}'..='\u{202E}'
                        | '\u{2060}'..='\u{2064}'
                        | '\u{2066}'..='\u{206F}'
                        | '\u{FEFF}'
                )
        })
        .take(max_chars)
        .collect()
}

/// Status bar segments for the active tab/pane (`cwd`, progress, bell, note).
#[must_use]
pub(crate) fn status_details(meta: &TabEvents, pane: PaneId) -> Vec<String> {
    let mut parts = Vec::new();
    if let Some(events) = meta.pane(pane) {
        if let Some(cwd) = &events.cwd {
            parts.push(format!("cwd {cwd}"));
        }
        if let Some(progress) = events.progress {
            parts.push(progress_label(progress));
        }
    }
    if meta.attention {
        parts.push("bell".to_owned());
    }
    if let Some(note) = &meta.notification {
        parts.push(format!("note: {note}"));
    }
    parts
}

/// Accessibility status suffix including cwd, progress, bell, note and exit code.
#[must_use]
pub(crate) fn a11y_details(meta: &TabEvents, pane: PaneId) -> Option<String> {
    let mut parts = status_details(meta, pane);
    if let Some(mark) = meta.pane(pane).and_then(|events| events.shell_mark)
        && let Some(code) = mark.exit_code
    {
        parts.push(format!("exit {code}"));
    }
    (!parts.is_empty()).then(|| parts.join(" | "))
}

fn progress_label(progress: ProgressState) -> String {
    let state = match progress.state {
        2 => "error",
        3 => "busy",
        4 => "warning",
        _ => "progress",
    };
    match progress.percent {
        Some(percent) => format!("{state} {percent}%"),
        None => state.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use corvnox_kernel::GraphicsEvent;

    use super::*;

    fn pane(n: u64) -> PaneId {
        PaneId::new(n)
    }

    fn denied() -> ClipboardConfig {
        ClipboardConfig::default()
    }

    fn allowed_write() -> ClipboardConfig {
        ClipboardConfig {
            osc52_write: true,
            osc52_read: false,
            ..ClipboardConfig::default()
        }
    }

    fn allowed_read() -> ClipboardConfig {
        ClipboardConfig {
            osc52_write: false,
            osc52_read: true,
            ..ClipboardConfig::default()
        }
    }

    #[test]
    fn title_is_sanitized_capped_and_empty_titles_ignored() {
        let mut meta = TabEvents::default();
        let report = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::TitleChanged("  \u{1b}]0;evil\u{7}\u{200b}  hi  ".to_owned()),
            denied(),
        );
        assert_eq!(report.title.as_deref(), Some("]0;evil  hi"));
        assert!(report.dirty);
        assert!(report.effects.is_empty());

        let long = "x".repeat(MAX_TITLE_CHARS + 50);
        let report = apply_event(&mut meta, pane(1), CoreEvent::TitleChanged(long), denied());
        assert_eq!(
            report.title.as_deref().map(|title| title.chars().count()),
            Some(MAX_TITLE_CHARS)
        );

        let report = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::TitleChanged("\u{1b}\u{7f}".to_owned()),
            denied(),
        );
        assert_eq!(report.title, None);
        assert!(!report.dirty);
    }

    #[test]
    fn cwd_is_bounded_per_pane_and_empty_clears() {
        let mut meta = TabEvents::default();
        let report = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::CwdChanged("/tmp/bad\npath".to_owned()),
            denied(),
        );
        assert!(report.dirty);
        assert_eq!(
            meta.pane(pane(1)).and_then(|events| events.cwd.as_deref()),
            Some("/tmp/badpath")
        );
        assert!(meta.pane(pane(2)).is_none());
        let long = format!("/{}", "a".repeat(MAX_CWD_CHARS + 10));
        apply_event(&mut meta, pane(2), CoreEvent::CwdChanged(long), denied());
        assert_eq!(
            meta.pane(pane(2))
                .and_then(|events| events.cwd.as_deref())
                .map(str::len),
            Some(MAX_CWD_CHARS)
        );
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::CwdChanged("   ".to_owned()),
            denied(),
        );
        assert_eq!(
            meta.pane(pane(1)).and_then(|events| events.cwd.as_deref()),
            None
        );
        meta.remove_pane(pane(1));
        assert!(meta.pane(pane(1)).is_none());
        assert!(meta.pane(pane(2)).is_some());
    }

    #[test]
    fn bell_requests_attention_and_marks_dirty() {
        let mut meta = TabEvents::default();
        let report = apply_event(&mut meta, pane(1), CoreEvent::Bell, denied());
        assert!(report.dirty);
        assert_eq!(
            report.effects,
            vec![
                EventEffect::RequestAttention,
                EventEffect::Effects(EffectEvent::Bell)
            ]
        );
        assert!(meta.attention());
        assert!(meta.clear_attention());
        assert!(!meta.attention());
        assert!(!meta.clear_attention());
    }

    #[test]
    fn notification_is_bounded_sanitized_and_not_system_chrome() {
        let mut meta = TabEvents::default();
        let raw = format!("\u{1b}]9;spoof\u{7}\n{}", "n".repeat(400));
        let report = apply_event(&mut meta, pane(1), CoreEvent::Notification(raw), denied());
        assert!(report.dirty);
        assert!(report.effects.is_empty());
        let stored = meta.notification().expect("notification");
        assert!(!stored.contains('\u{1b}'));
        assert_eq!(stored.chars().count(), MAX_NOTIFICATION_CHARS);
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Notification("\u{1b}\u{7}".to_owned()),
            denied(),
        );
        assert!(meta.notification().is_some());
    }

    #[test]
    fn progress_validates_bounds_and_state_zero_clears() {
        let mut meta = TabEvents::default();
        let report = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Progress {
                state: 1,
                percent: Some(42),
            },
            denied(),
        );
        assert!(report.dirty);
        assert_eq!(
            meta.pane(pane(1)).and_then(|events| events.progress),
            Some(ProgressState {
                state: 1,
                percent: Some(42)
            })
        );
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Progress {
                state: 4,
                percent: Some(150),
            },
            denied(),
        );
        assert_eq!(
            meta.pane(pane(1)).and_then(|events| events.progress),
            Some(ProgressState {
                state: 4,
                percent: None
            })
        );
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Progress {
                state: 9,
                percent: Some(10),
            },
            denied(),
        );
        assert_eq!(
            meta.pane(pane(1)).and_then(|events| events.progress),
            Some(ProgressState {
                state: 4,
                percent: None
            })
        );
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Progress {
                state: 0,
                percent: None,
            },
            denied(),
        );
        assert_eq!(meta.pane(pane(1)).and_then(|events| events.progress), None);
    }

    #[test]
    fn shell_mark_and_hyperlink_are_stored_without_side_effects() {
        let mut meta = TabEvents::default();
        let report = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ShellMark {
                kind: ShellMarkKind::CommandEnd,
                exit_code: Some(7),
            },
            denied(),
        );
        assert!(report.effects.is_empty());
        assert_eq!(
            meta.pane(pane(1)).and_then(|events| events.shell_mark),
            Some(ShellMarkState {
                kind: ShellMarkKind::CommandEnd,
                exit_code: Some(7)
            })
        );
        let report = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Hyperlink {
                uri: "https://example.test/\u{1b}\u{200b}a".to_owned(),
            },
            denied(),
        );
        assert!(!report.dirty);
        assert!(report.effects.is_empty());
        assert_eq!(
            meta.pane(pane(1))
                .and_then(|events| events.hyperlink.as_deref()),
            Some("https://example.test/a")
        );
        for bad in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "ssh://host",
            "noscheme",
            "1http://example.test",
        ] {
            apply_event(
                &mut meta,
                pane(1),
                CoreEvent::Hyperlink {
                    uri: bad.to_owned(),
                },
                denied(),
            );
            assert_eq!(
                meta.pane(pane(1))
                    .and_then(|events| events.hyperlink.as_deref()),
                None,
                "{bad:?} must be rejected without opening"
            );
        }
        let long = format!("https://example.test/{}", "p".repeat(2000));
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Hyperlink { uri: long },
            denied(),
        );
        assert_eq!(
            meta.pane(pane(1))
                .and_then(|events| events.hyperlink.as_deref())
                .map(str::len),
            Some(MAX_HYPERLINK_CHARS)
        );
    }

    #[test]
    fn osc52_writes_follow_policy_and_sanitize_text() {
        let mut meta = TabEvents::default();
        let quiet = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ClipboardWrite {
                selection: b'c',
                payload: b"aGVsbG8=".to_vec(),
            },
            denied(),
        );
        assert!(quiet.effects.is_empty());
        assert!(!quiet.dirty);

        // Base64 of "\x1b]0;x\x07\n": control chars stripped, newline kept.
        let payload = b"G10wO3gHCg==".to_vec();
        let write = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ClipboardWrite {
                selection: b'p',
                payload: payload.clone(),
            },
            allowed_write(),
        );
        assert_eq!(
            write.effects,
            vec![EventEffect::WriteClipboard("]0;x\n".to_owned())]
        );
        let wrong_selection = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ClipboardWrite {
                selection: b'q',
                payload: payload.clone(),
            },
            allowed_write(),
        );
        assert!(wrong_selection.effects.is_empty());
        let invalid = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ClipboardWrite {
                selection: b'c',
                payload: b"***".to_vec(),
            },
            allowed_write(),
        );
        assert!(invalid.effects.is_empty());
    }

    #[test]
    fn osc52_reads_are_denied_by_default_and_never_leak_content() {
        let mut meta = TabEvents::default();
        let quiet = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ClipboardRead { selection: b'c' },
            denied(),
        );
        assert!(quiet.effects.is_empty());
        let empty = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ClipboardRead { selection: b'p' },
            allowed_read(),
        );
        assert_eq!(
            empty.effects,
            vec![EventEffect::Reply(b"\x1b]52;p;\x07".to_vec())]
        );
        let unsupported = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ClipboardRead { selection: b'q' },
            allowed_read(),
        );
        assert!(unsupported.effects.is_empty());
    }

    #[test]
    fn status_and_a11y_details_compose_metadata() {
        let mut meta = TabEvents::default();
        assert!(status_details(&meta, pane(1)).is_empty());
        assert_eq!(a11y_details(&meta, pane(1)), None);

        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::CwdChanged("/work".to_owned()),
            denied(),
        );
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Progress {
                state: 3,
                percent: None,
            },
            denied(),
        );
        apply_event(&mut meta, pane(1), CoreEvent::Bell, denied());
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Notification("done".to_owned()),
            denied(),
        );
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::ShellMark {
                kind: ShellMarkKind::CommandEnd,
                exit_code: Some(0),
            },
            denied(),
        );
        assert_eq!(
            status_details(&meta, pane(1)),
            vec![
                "cwd /work".to_owned(),
                "busy".to_owned(),
                "bell".to_owned(),
                "note: done".to_owned()
            ]
        );
        assert_eq!(
            a11y_details(&meta, pane(1)).as_deref(),
            Some("cwd /work | busy | bell | note: done | exit 0")
        );
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Progress {
                state: 1,
                percent: Some(50),
            },
            denied(),
        );
        assert!(status_details(&meta, pane(1)).contains(&"progress 50%".to_owned()));
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Progress {
                state: 2,
                percent: Some(1),
            },
            denied(),
        );
        assert!(status_details(&meta, pane(1)).contains(&"error 1%".to_owned()));
        apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Progress {
                state: 4,
                percent: None,
            },
            denied(),
        );
        assert!(status_details(&meta, pane(1)).contains(&"warning".to_owned()));
        // Graphics/scroll are no-ops here so the pump keeps its dedicated path.
        let graphics = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Graphics(GraphicsEvent::Clear),
            denied(),
        );
        assert_eq!(graphics, EventReport::default());
        let scroll = apply_event(
            &mut meta,
            pane(1),
            CoreEvent::Scroll { delta_rows: 3 },
            denied(),
        );
        assert_eq!(scroll, EventReport::default());
    }
}
