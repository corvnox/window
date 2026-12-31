// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn notification_center_is_bounded_sanitized_and_quiet() {
    let mut center = NotificationCenter::new(2, true, true);
    assert!(center.push(NotificationKind::Bell, 1, "bell"));
    assert!(!center.push(NotificationKind::Bell, 1, "bell"));
    assert!(center.push(NotificationKind::Notification, 1, "msg\u{1b}[31m\u{200b}"));
    assert!(center.push(NotificationKind::Status, 0, "third"));
    assert_eq!(center.len(), 2);
    assert_eq!(center.entries()[0].text, "msg[31m");
    assert_eq!(center.entries()[1].text, "third");
    assert!(center.toggle());
    assert!(center.is_visible());
    center.close();
    assert!(!center.is_visible());
    let mut disabled = NotificationCenter::new(4, true, false);
    assert!(!disabled.push(NotificationKind::Bell, 1, "x"));
}

#[test]
fn confirm_state_links_dropped_and_cancel() {
    let mut state = ConfirmState::default();
    assert_eq!(state.handle_key(Some(true)), ConfirmOutcome::None);
    state.open(ConfirmKind::OpenLink("https://example.com".into()));
    assert!(state.is_open());
    assert!(state.summary().contains("https://example.com"));
    assert_eq!(state.handle_key(None), ConfirmOutcome::Handled);
    assert_eq!(
        state.handle_key(Some(true)),
        ConfirmOutcome::Confirmed(ConfirmKind::OpenLink("https://example.com".into()))
    );
    assert!(!state.is_open());

    assert!(state.open_dropped(&["/tmp/a b".into(), "/tmp/c\u{1b}d".into()]));
    assert_eq!(state.summary(), "Paste dropped files: '/tmp/a b' '/tmp/cd'");
    assert_eq!(state.handle_key(Some(false)), ConfirmOutcome::Cancelled);
    assert!(!state.open_dropped(&["  ".into()]));
}

#[test]
fn dropped_files_quotes_and_bounds() {
    assert_eq!(
        format_dropped_files(&["/a b".into(), "/it's".into()]),
        Some("'/a b' '/it'\\''s'".into())
    );
    assert_eq!(format_dropped_files(&[]), None);
    let many: Vec<String> = (0..100).map(|i| format!("/tmp/{i}")).collect();
    let formatted = format_dropped_files(&many).unwrap();
    assert!(formatted.len() <= MAX_DROPPED_BYTES);
    assert_eq!(formatted.matches("'/tmp/").count(), MAX_DROPPED_FILES);
}
