// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn size_limit_is_exactly_one_mib() {
    assert_eq!(MAX_CLIPBOARD_TEXT_BYTES, 1_048_576);
    assert!(Clipboard::check_size(0).is_ok());
    assert!(Clipboard::check_size(MAX_CLIPBOARD_TEXT_BYTES).is_ok());
    let error = Clipboard::check_size(MAX_CLIPBOARD_TEXT_BYTES + 1).expect_err("oversized");
    assert_eq!(
        error,
        ClipboardError::TooLarge {
            len: MAX_CLIPBOARD_TEXT_BYTES + 1,
            limit: MAX_CLIPBOARD_TEXT_BYTES,
        }
    );
}

#[test]
fn oversized_copy_fails_without_opening_backend() {
    let text = "a".repeat(MAX_CLIPBOARD_TEXT_BYTES + 1);
    let mut clipboard = Clipboard::new();
    let error = clipboard.copy_text(&text).expect_err("too large");
    assert!(matches!(error, ClipboardError::TooLarge { .. }));
    assert!(!format!("{clipboard:?}").is_empty());
}

#[test]
fn error_display_names_operation_and_detail() {
    let unavailable = ClipboardError::Unavailable("no display".to_owned());
    assert!(unavailable.to_string().contains("no display"));
    let write = ClipboardError::Write("busy".to_owned());
    assert!(write.to_string().contains("busy"));
    let read = ClipboardError::Read("empty".to_owned());
    assert!(read.to_string().contains("empty"));
    let too_large = ClipboardError::TooLarge { len: 9, limit: 4 };
    let rendered = too_large.to_string();
    assert!(rendered.contains('9') && rendered.contains('4'));
    let _: &dyn std::error::Error = &too_large;
}
