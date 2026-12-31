// SPDX-License-Identifier: GPL-3.0-or-later

//! Shell mark and hyperlink metadata tests.

use corvnox_kernel::{CoreEvent, ShellMarkKind};

use super::super::types::{MAX_HYPERLINK_CHARS, ShellMarkState};
use super::super::{TabEvents, apply_event};
use super::support::{denied, pane};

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
