// SPDX-License-Identifier: GPL-3.0-or-later

//! OSC 52 clipboard write and read policy tests.

use corvnox_kernel::CoreEvent;

use super::super::{EventEffect, TabEvents, apply_event};
use super::support::{allowed_read, allowed_write, denied, pane};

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
