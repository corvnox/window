// SPDX-License-Identifier: GPL-3.0-or-later

use crate::clipboard::PasteRisk;

use super::PasteConfirmState;
use super::preview::{PREVIEW_CHARS, preview_text};

#[test]
fn preview_escapes_controls_and_truncates() {
    let text = String::from("line1\r\n\u{1b}[31m\tend");
    let preview = preview_text(&text);
    assert_eq!(preview, "line1\\r\\n\\u{1b}[31m\\tend");
    assert!(!preview.contains('\u{1b}'));
    let long = "a".repeat(PREVIEW_CHARS + 10);
    let preview = preview_text(&long);
    assert!(preview.ends_with('…'));
    assert_eq!(preview.chars().count(), PREVIEW_CHARS + 1);
    assert_eq!(preview_text("short"), "short");
}

#[test]
fn open_confirm_take_and_cancel_flow() {
    let mut state = PasteConfirmState::default();
    assert!(!state.is_open());
    assert!(state.risk().is_none());
    assert!(state.text().is_none());
    assert_eq!(state.preview(), "");
    assert!(state.take().is_none());

    let risk = PasteRisk::assess("a\nb");
    state.open("a\nb".to_owned(), risk);
    assert!(state.is_open());
    assert_eq!(state.risk(), Some(risk));
    assert_eq!(state.text(), Some("a\nb"));
    assert_eq!(state.preview(), "a\\nb");
    assert_eq!(state.take(), Some("a\nb".to_owned()));
    assert!(!state.is_open());
    assert!(state.take().is_none());

    state.open("x".to_owned(), PasteRisk::assess("x"));
    state.cancel();
    assert!(!state.is_open());
    assert!(state.text().is_none());
}
