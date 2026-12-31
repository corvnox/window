// SPDX-License-Identifier: GPL-3.0-or-later

//! Title and working-directory event tests.

use corvnox_kernel::CoreEvent;

use super::super::types::{MAX_CWD_CHARS, MAX_TITLE_CHARS};
use super::super::{TabEvents, apply_event};
use super::support::{denied, pane};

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
