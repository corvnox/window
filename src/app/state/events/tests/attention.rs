// SPDX-License-Identifier: GPL-3.0-or-later

//! Bell attention and bounded notification tests.

use corvnox_kernel::CoreEvent;

use crate::effects::Event as EffectEvent;

use super::super::types::MAX_NOTIFICATION_CHARS;
use super::super::{EventEffect, TabEvents, apply_event};
use super::support::{denied, pane};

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
