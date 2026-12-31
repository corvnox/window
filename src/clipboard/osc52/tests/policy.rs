// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::*;
use super::support::{allow_all, allow_read};
use crate::config::ClipboardConfig;

#[test]
fn default_policy_denies_writes_and_reads() {
    let config = ClipboardConfig::default();
    assert_eq!(
        plan_osc52_write(b'c', b"aGVsbG8=", config),
        Osc52Write::Denied
    );
    assert_eq!(plan_osc52_read(b'c', config), None);
    assert_eq!(plan_osc52_read(b'p', config), None);
}

#[test]
fn write_policy_accepts_only_clipboard_and_primary() {
    let payload = b"aGVsbG8=";
    assert_eq!(
        plan_osc52_write(b'c', payload, allow_all()),
        Osc52Write::Write("hello".to_owned())
    );
    assert_eq!(
        plan_osc52_write(b'p', payload, allow_all()),
        Osc52Write::Write("hello".to_owned())
    );
    for selection in *b"qs07X" {
        assert_eq!(
            plan_osc52_write(selection, payload, allow_all()),
            Osc52Write::Denied
        );
    }
}

#[test]
fn read_reply_is_explicitly_empty_and_opt_in() {
    assert_eq!(plan_osc52_read(b'c', allow_read()), Some(b'c'));
    assert_eq!(plan_osc52_read(b'p', allow_read()), Some(b'p'));
    assert_eq!(plan_osc52_read(b'q', allow_read()), None);
    assert_eq!(
        plan_osc52_write(b'c', b"aGVsbG8=", allow_read()),
        Osc52Write::Denied
    );
    assert_eq!(empty_read_reply(b'c'), Some(b"\x1b]52;c;\x07".to_vec()));
    assert_eq!(empty_read_reply(b'p'), Some(b"\x1b]52;p;\x07".to_vec()));
    assert_eq!(empty_read_reply(b'q'), None);
}

#[test]
fn oversized_write_is_rejected_not_truncated() {
    let encoded = vec![b'A'; (MAX_OSC52_DECODED_BYTES / 3 + 1) * 4];
    assert!(matches!(
        plan_osc52_write(b'c', &encoded, allow_all()),
        Osc52Write::Rejected(Osc52Error::TooLarge { .. })
    ));
}
