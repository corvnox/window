// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn single_line_printable_text_is_safe() {
    let risk = PasteRisk::assess("ls -la /tmp/file.txt");
    assert!(!risk.requires_confirmation());
    assert!(!risk.multiline);
    assert!(!risk.control);
    assert!(!risk.large);
    assert_eq!(risk.bytes, 20);
    assert!(risk.reasons().is_empty());
    assert!(!PasteRisk::assess("").requires_confirmation());
    assert!(!PasteRisk::assess("héllo 世界").requires_confirmation());
}

#[test]
fn cr_lf_crlf_and_control_characters_require_confirmation() {
    for text in ["a\nb", "a\rb", "a\r\nb", "\n"] {
        let risk = PasteRisk::assess(text);
        assert!(risk.multiline, "{text:?}");
        assert!(risk.requires_confirmation(), "{text:?}");
        assert!(risk.reasons().contains(&"multiline (CR/LF)"));
    }
    for text in ["a\u{1b}[31mb", "a\tb", "a\u{0}b", "a\u{7f}b", "a\u{9b}b"] {
        let risk = PasteRisk::assess(text);
        assert!(risk.control, "{text:?}");
        assert!(risk.requires_confirmation(), "{text:?}");
        assert!(risk.reasons().contains(&"control characters"));
    }
    let both = PasteRisk::assess("echo hi\r\n\u{1b}[0m");
    assert!(both.multiline && both.control);
    assert_eq!(both.reasons().len(), 2);
}

#[test]
fn size_cap_is_exactly_256_kib() {
    assert_eq!(MAX_UNCONFIRMED_PASTE_BYTES, 262_144);
    let at_limit = "a".repeat(MAX_UNCONFIRMED_PASTE_BYTES);
    let risk = PasteRisk::assess(&at_limit);
    assert!(!risk.large);
    assert!(!risk.requires_confirmation());
    let over = "a".repeat(MAX_UNCONFIRMED_PASTE_BYTES + 1);
    let risk = PasteRisk::assess(&over);
    assert!(risk.large);
    assert!(risk.requires_confirmation());
    assert_eq!(risk.bytes, MAX_UNCONFIRMED_PASTE_BYTES + 1);
    assert!(risk.reasons().contains(&"large payload"));
}
