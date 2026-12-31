// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip close and activation calculation tests.

use super::close::{activation_target, active_after_close};

#[test]
fn closing_before_active_shifts_active_left() {
    assert_eq!(active_after_close(3, 2, 0), Some(1));
    assert_eq!(active_after_close(4, 3, 1), Some(2));
}

#[test]
fn closing_active_or_after_keeps_valid_neighbor() {
    assert_eq!(active_after_close(3, 1, 1), Some(1));
    assert_eq!(active_after_close(3, 2, 2), Some(1));
    assert_eq!(active_after_close(3, 0, 2), Some(0));
    assert_eq!(active_after_close(2, 1, 0), Some(0));
}

#[test]
fn closing_last_or_invalid_requests_exit() {
    assert_eq!(active_after_close(1, 0, 0), None);
    assert_eq!(active_after_close(3, 0, 3), None);
}

#[test]
fn activation_accepts_valid_indices_and_ignores_out_of_range() {
    assert_eq!(activation_target(2, 3), Some(2));
    assert_eq!(activation_target(0, 3), Some(0));
    assert_eq!(activation_target(3, 3), None);
}
