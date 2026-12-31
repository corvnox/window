// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::*;

#[test]
fn rejects_invalid_utf8_and_sanitizes_controls() {
    assert_eq!(decode_osc52_text(b"/w==", 16), Err(Osc52Error::InvalidUtf8));
    // ESC ] 0 ; spoof BEL + newline: BEL/ESC are stripped, LF is kept.
    assert_eq!(
        decode_osc52_text(b"G10wO3Nwb29mBwo=", 64).expect("decode"),
        "]0;spoof\n"
    );
    let text = sanitize_clipboard_text("a\tb\r\nc\u{1b}[31m\u{200b}d\u{feff}e\u{7f}");
    assert_eq!(text, "a\tb\r\nc[31mde");
}
