// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::*;

#[test]
fn base64_decodes_padded_and_unpadded_standard_alphabet() {
    assert_eq!(decode_base64(b"", 16).expect("empty"), b"");
    assert_eq!(decode_base64(b"Zg==", 16).expect("f"), b"f");
    assert_eq!(decode_base64(b"Zg", 16).expect("unpadded f"), b"f");
    assert_eq!(decode_base64(b"Zm8=", 16).expect("fo"), b"fo");
    assert_eq!(decode_base64(b"Zm8", 16).expect("unpadded fo"), b"fo");
    assert_eq!(decode_base64(b"Zm9v", 16).expect("foo"), b"foo");
    assert_eq!(decode_base64(b"Zm9vYmFy", 16).expect("foobar"), b"foobar");
    assert_eq!(
        decode_base64(b"++//", 16).expect("chars"),
        [0xfb, 0xef, 0xff]
    );
}

#[test]
fn base64_rejects_malformed_input() {
    for bad in [
        &b"Z"[..],
        &b"Zg==="[..],
        &b"Z=g="[..],
        &b"Z g="[..],
        &b"Zg==\n"[..],
        &b"Zm9-"[..],
        &b"Zm9_"[..],
        &b"!z=="[..],
    ] {
        assert_eq!(
            decode_base64(bad, 16),
            Err(Osc52Error::InvalidBase64),
            "{bad:?}"
        );
    }
}

#[test]
fn base64_and_text_enforce_decoded_cap() {
    assert_eq!(MAX_OSC52_DECODED_BYTES, 1_048_576);
    assert_eq!(decode_base64(b"AAAA", 3).expect("exact"), [0, 0, 0]);
    assert_eq!(
        decode_base64(b"AAAA", 2),
        Err(Osc52Error::TooLarge { len: 3, limit: 2 })
    );
    assert_eq!(
        decode_base64(b"AAAAAAAA", 3),
        Err(Osc52Error::TooLarge { len: 8, limit: 4 })
    );
}
