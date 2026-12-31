// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::skin::is_valid_skin_name;

#[test]
fn skin_name_syntax_matches_lowercase_bounded_id() {
    for valid in ["kitty", "a", "my-skin_2", "0", "a-b"] {
        assert!(is_valid_skin_name(valid), "{valid}");
    }
    for invalid in [
        "", "Kitty", "-kitty", "kitty-", "_kitty", "kitty_", "bad name", "bad/name", "kitty!", "é",
    ] {
        assert!(!is_valid_skin_name(invalid), "{invalid:?}");
    }
    assert!(is_valid_skin_name(&"a".repeat(64)));
    assert!(!is_valid_skin_name(&"a".repeat(65)));
}
